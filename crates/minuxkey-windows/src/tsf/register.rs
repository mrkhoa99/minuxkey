//! Registering MinuxKey with Windows: what `regsvr32` runs (research R4, contracts/tip.md).
//!
//! Three things make Windows list MinuxKey as a Vietnamese keyboard:
//! 1. **The COM class**: `HKLM\Software\Classes\CLSID\{…}\InprocServer32` = this DLL's path
//!    (on Arm64: the Arm64X forwarder's, see `crate::forwarder`).
//!    A 32-bit DLL (run by the 32-bit `regsvr32`) lands in the 32-bit registry view
//!    automatically, which is where 32-bit apps look.
//! 2. **The TSF profile**: Vietnamese, named "MinuxKey", with the VI icon.
//! 3. **The TSF categories**: "this is a keyboard", "it underlines through display attributes",
//!    "it works in modern apps and the search box", "it has a tray icon".
//!
//! Microsoft asks input methods to use the TSF APIs for 2 and 3 rather than writing those
//! registry entries directly; 1 is ordinary COM registration.

use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoUninitialize,
};
use windows::Win32::System::Registry::{
    HKEY, HKEY_LOCAL_MACHINE, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey,
    RegCreateKeyExW, RegDeleteTreeW, RegSetValueExW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::HKL;
use windows::Win32::UI::TextServices::{
    CLSID_TF_CategoryMgr, CLSID_TF_InputProcessorProfiles, GUID_TFCAT_DISPLAYATTRIBUTEPROVIDER,
    GUID_TFCAT_TIP_KEYBOARD, GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT, GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT,
    GUID_TFCAT_TIPCAP_UIELEMENTENABLED, ITfCategoryMgr, ITfInputProcessorProfileMgr,
    ITfInputProcessorProfiles,
};
use windows_core::{GUID, HRESULT, HSTRING, PCWSTR, Result};

use super::{CLSID_MINUXKEY, DESCRIPTION, LANGID_VIETNAMESE, PROFILE_MINUXKEY, module_path};

/// The categories MinuxKey belongs to (data-model.md, "Keyboard registration").
const CATEGORIES: [GUID; 5] = [
    GUID_TFCAT_TIP_KEYBOARD,
    GUID_TFCAT_DISPLAYATTRIBUTEPROVIDER,
    GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT,
    GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT,
    GUID_TFCAT_TIPCAP_UIELEMENTENABLED,
];

/// Registers the COM class, the profile and the categories. If any step fails, whatever was
/// already written is removed again, so a failed `regsvr32` leaves nothing half-registered.
pub fn register() -> Result<()> {
    with_com(|| {
        let result = register_class()
            .and_then(|()| register_profile())
            .and_then(|()| register_categories());
        if result.is_err() {
            // Roll back; the original error is the one worth reporting.
            let _ = unregister_steps();
        }
        result
    })
}

/// Removes everything [`register`] added. Pieces that are already gone are fine.
pub fn unregister() -> Result<()> {
    with_com(unregister_steps)
}

/// Is MinuxKey's profile registered for Vietnamese? (Used by the `check-profile` example and the
/// CI smoke test, research R12.) Asks for this exact profile, so it works even where the
/// Vietnamese language isn't installed for the user (as on CI runners).
pub fn is_registered() -> Result<bool> {
    with_com(|| {
        // SAFETY: creating a system COM object by its documented class ID.
        let profiles: ITfInputProcessorProfiles = unsafe {
            CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)
        }?;
        // SAFETY: the GUID pointers point to constants. An error means "no such profile".
        let description = unsafe {
            profiles.GetLanguageProfileDescription(
                &CLSID_MINUXKEY,
                LANGID_VIETNAMESE,
                &PROFILE_MINUXKEY,
            )
        };
        Ok(description.is_ok_and(|name| String::from_utf16_lossy(&name) == DESCRIPTION))
    })
}

/// Creates MinuxKey's COM object in this process, as an app does when the user picks the
/// keyboard, and releases it again. `Ok` means Windows found the registered DLL and it loaded in
/// a process of this architecture (used by the `load-tip` example in CI, 013 research R6).
pub fn create_object() -> Result<()> {
    with_com(|| {
        // SAFETY: creating an in-process object by its class ID; Windows loads the registered DLL.
        let object: windows_core::IUnknown =
            unsafe { CoCreateInstance(&CLSID_MINUXKEY, None, CLSCTX_INPROC_SERVER) }?;
        // Released here, before `with_com` shuts COM down on this thread.
        drop(object);
        Ok(())
    })
}

fn unregister_steps() -> Result<()> {
    // Try every step even if one fails, and report the first failure.
    let categories = unregister_categories();
    let profile = unregister_profile();
    let class = unregister_class();
    categories.and(profile).and(class)
}

/// Runs `f` with COM initialized on this thread (single-threaded apartment, as TSF wants).
fn with_com<T>(f: impl FnOnce() -> Result<T>) -> Result<T> {
    // SAFETY: initializing COM for the current thread; balanced by `CoUninitialize` below when
    // it succeeded. If the thread already uses COM in another mode, we just use it as it is.
    let init = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let result = f();
    if init.is_ok() {
        // SAFETY: balances the successful `CoInitializeEx` above, on the same thread.
        unsafe { CoUninitialize() };
    }
    result
}

fn profile_manager() -> Result<ITfInputProcessorProfileMgr> {
    // SAFETY: creating a system COM object by its documented class ID.
    unsafe { CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER) }
}

fn category_manager() -> Result<ITfCategoryMgr> {
    // SAFETY: creating a system COM object by its documented class ID.
    unsafe { CoCreateInstance(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER) }
}

fn register_profile() -> Result<()> {
    let manager = profile_manager()?;
    let description: Vec<u16> = DESCRIPTION.encode_utf16().collect();
    let icon_file = module_path()?;
    // SAFETY: the GUID pointers point to constants; the slices are valid for the call. Icon
    // index 0 is the first icon in the DLL: the bamboo leaf (`IDI_LEAF`, the lowest resource ID).
    // No substitute keyboard layout.
    unsafe {
        manager.RegisterProfile(
            &CLSID_MINUXKEY,
            LANGID_VIETNAMESE,
            &PROFILE_MINUXKEY,
            &description,
            &icon_file,
            0,
            HKL::default(),
            0,
            true,
            0,
        )
    }
}

fn unregister_profile() -> Result<()> {
    let manager = profile_manager()?;
    // SAFETY: the GUID pointers point to constants.
    let result = unsafe {
        manager.UnregisterProfile(&CLSID_MINUXKEY, LANGID_VIETNAMESE, &PROFILE_MINUXKEY, 0)
    };
    // Not registered (any more) is what we wanted.
    result.or_else(|err| {
        if is_not_found(err.code()) {
            Ok(())
        } else {
            Err(err)
        }
    })
}

fn register_categories() -> Result<()> {
    let manager = category_manager()?;
    for category in &CATEGORIES {
        // SAFETY: the GUID pointers point to constants or to `CATEGORIES`, valid for the call.
        unsafe { manager.RegisterCategory(&CLSID_MINUXKEY, category, &CLSID_MINUXKEY) }?;
    }
    Ok(())
}

fn unregister_categories() -> Result<()> {
    let manager = category_manager()?;
    let mut first_error = Ok(());
    for category in &CATEGORIES {
        // SAFETY: as in `register_categories`.
        let result =
            unsafe { manager.UnregisterCategory(&CLSID_MINUXKEY, category, &CLSID_MINUXKEY) };
        if let Err(err) = result {
            if !is_not_found(err.code()) && first_error.is_ok() {
                first_error = Err(err);
            }
        }
    }
    first_error
}

/// `{6176EC9D-…}`, the form the registry uses.
fn clsid_string() -> String {
    format!("{{{CLSID_MINUXKEY:?}}}")
}

fn register_class() -> Result<()> {
    let clsid_key = format!(r"Software\Classes\CLSID\{}", clsid_string());
    let class = Key::create(HKEY_LOCAL_MACHINE, &clsid_key)?;
    class.set_string(None, DESCRIPTION)?;
    let server = Key::create(class.0, "InprocServer32")?;
    // On an Arm64 PC this code runs as `minuxkey_arm64.dll`, reached through the Arm64X
    // forwarder `minuxkey.dll`; register the forwarder, so x64 apps load their own build too
    // (013 research R2). Everywhere else this is the DLL's own path. (The profile's icon file
    // stays the real DLL: the forwarder has no icons.)
    let module = String::from_utf16_lossy(&module_path()?);
    let path =
        crate::forwarder::inproc_server_path(&module, |file| std::path::Path::new(file).exists());
    server.set_string(None, &path)?;
    server.set_string(Some("ThreadingModel"), "Apartment")
}

fn unregister_class() -> Result<()> {
    let clsid_key = HSTRING::from(format!(r"Software\Classes\CLSID\{}", clsid_string()));
    // SAFETY: a predefined root key and a valid, zero-terminated key name.
    let status = unsafe { RegDeleteTreeW(HKEY_LOCAL_MACHINE, &clsid_key) };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    check(status)
}

/// An open registry key, closed when dropped (Rust's `Drop` plays the role of `finally`).
struct Key(HKEY);

impl Key {
    fn create(parent: HKEY, name: &str) -> Result<Key> {
        let name = HSTRING::from(name);
        let mut key = HKEY::default();
        // SAFETY: `parent` is a predefined or open key; `name` is zero-terminated; `key` is
        // writable. The new key is closed by `Drop`.
        let status = unsafe {
            RegCreateKeyExW(
                parent,
                &name,
                None,
                PCWSTR::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_WRITE,
                None,
                &mut key,
                None,
            )
        };
        check(status)?;
        Ok(Key(key))
    }

    /// Sets a `REG_SZ` value (`None` = the key's default value).
    fn set_string(&self, name: Option<&str>, value: &str) -> Result<()> {
        let name = name.map(HSTRING::from);
        let name = name.as_ref().map_or(PCWSTR::null(), |n| PCWSTR(n.as_ptr()));
        // REG_SZ data is the UTF-16 string *with* its terminating zero, as bytes.
        let bytes: Vec<u8> = value
            .encode_utf16()
            .chain(std::iter::once(0))
            .flat_map(u16::to_le_bytes)
            .collect();
        // SAFETY: `self.0` is an open key; `name` is null or a zero-terminated string that lives
        // until the end of this function; `bytes` is valid for the call.
        check(unsafe { RegSetValueExW(self.0, name, None, REG_SZ, Some(&bytes)) })
    }
}

impl Drop for Key {
    fn drop(&mut self) {
        // SAFETY: `self.0` was opened by `RegCreateKeyExW` and is closed exactly once, here.
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

/// A registry status as a `Result`.
pub(crate) fn check(status: WIN32_ERROR) -> Result<()> {
    if status == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(hresult_from_win32(status).into())
    }
}

/// Does this error mean "it wasn't there"? Unregistering something absent is fine.
fn is_not_found(code: HRESULT) -> bool {
    code == hresult_from_win32(ERROR_FILE_NOT_FOUND)
        // TSF reports a missing profile or category as E_INVALIDARG or S_FALSE-like codes.
        || code == windows::Win32::Foundation::E_INVALIDARG
}

/// A Win32 error code as an `HRESULT` (Windows' `HRESULT_FROM_WIN32`): facility 7, error bit set.
fn hresult_from_win32(status: WIN32_ERROR) -> HRESULT {
    if status.0 == 0 {
        return HRESULT(0);
    }
    // `as i32` reinterprets the bits: an HRESULT with the error bit set is negative.
    HRESULT(((status.0 & 0xFFFF) | 0x8007_0000) as i32)
}
