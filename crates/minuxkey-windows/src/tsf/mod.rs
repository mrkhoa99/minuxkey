//! The bridge to Windows' Text Services Framework (TSF) and COM. Windows only.
//!
//! This is the only module of the crate where `unsafe` is allowed (constitution IV): calling
//! Windows APIs and receiving raw pointers from COM is `unsafe` in Rust, because the compiler
//! can't check what the other side does. Every `unsafe` block says why it is sound in a
//! `// SAFETY:` comment.
//!
//! - [`register`]: what `regsvr32` runs: COM class, TSF profile, categories (research R4); and
//!   what `rundll32 minuxkey.dll,ActivateForSession` runs at sign-in (research R10).
//! - `class_factory`: how Windows creates MinuxKey's objects.
//! - `tip`: the text input processor itself (research R6).
//!
//! Privacy: nothing here logs, stores or sends typed text (constitution IV).
#![allow(unsafe_code)]

mod class_factory;
mod compartments;
mod composition;
mod display_attr;
mod indicator;
mod keys;
pub mod register;
mod tip;

use std::cell::{RefCell, RefMut};
use std::ffi::c_void;
use std::sync::atomic::{AtomicPtr, AtomicUsize, Ordering};

use windows::Win32::Foundation::{
    CLASS_E_CLASSNOTAVAILABLE, E_POINTER, HINSTANCE, HMODULE, S_FALSE, S_OK,
};
use windows::Win32::System::Com::IClassFactory;
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::Win32::System::SystemServices::DLL_PROCESS_ATTACH;
use windows_core::{BOOL, GUID, HRESULT, Interface};

// MinuxKey's fixed identity (contracts/tip.md, "Identity"). Generated once in feature 012; they
// must never change, or existing installs would point at a class that no longer exists.

/// The COM class of MinuxKey's text input processor.
pub const CLSID_MINUXKEY: GUID = GUID::from_u128(0x6176ec9d_cece_41cf_bce5_05c47d5daece);
/// MinuxKey's language profile (one per language; we have only Vietnamese).
pub const PROFILE_MINUXKEY: GUID = GUID::from_u128(0xa486f0d5_12e4_4619_8ac5_f3d661682e09);
/// The display attribute of a word in progress: underlined (research R7).
pub const GUID_ATTR_INPUT: GUID = GUID::from_u128(0x90df875d_4d86_4321_a6f6_85366ceab38c);
/// Global compartment: Vietnamese on or off (research R8).
pub const GUID_COMPARTMENT_ENABLED: GUID = GUID::from_u128(0xd1379d14_1ba2_421e_bebc_625a7d6f1f55);
/// Global compartment: the input method (Telex or VNI).
pub const GUID_COMPARTMENT_METHOD: GUID = GUID::from_u128(0x1540e369_cc1f_4524_89e6_7b6427eff9d0);
/// Global compartment: the tone style (new or old).
pub const GUID_COMPARTMENT_TONE: GUID = GUID::from_u128(0x23d98799_63cc_45d3_9299_2735cf0643a6);

/// Vietnamese (Vietnam), the language MinuxKey registers under.
pub const LANGID_VIETNAMESE: u16 = 0x042A;
/// The name Windows shows for the keyboard.
pub const DESCRIPTION: &str = "MinuxKey";
/// Resource ID of the bamboo leaf: the keyboard's own icon (index 0 in the DLL, as registered).
/// No letters, so in Windows' keyboard lists it never looks like a mode (as on macOS).
pub const IDI_LEAF: u16 = 100;
/// Resource ID of the VI input-mode icon (`res/minuxkey.rc.in`).
pub const IDI_VI: u16 = 101;
/// Resource ID of the EN icon.
pub const IDI_EN: u16 = 102;

/// `RefCell` for state inside a COM object that Windows only ever calls on one thread.
///
/// The `windows` crate requires every COM object to be `Send + Sync`, because COM objects *can*
/// be used from several threads. `RefCell` is neither. But MinuxKey registers with
/// `ThreadingModel=Apartment`: COM then promises to call each object only on the thread (the
/// *apartment*) that created it, and TSF itself calls a text input processor only on its UI
/// thread. So the `RefCell` is never touched by two threads, and claiming `Send + Sync` is sound.
///
/// `RefCell` still checks borrows at run time: if TSF called back into us while we held a
/// borrow, we would get a clear panic instead of silent corruption. The code never holds a
/// borrow across a call into Windows, to avoid that.
pub(crate) struct ApartmentCell<T>(RefCell<T>);

// SAFETY: see the type's documentation: an apartment-threaded COM object is only used on its own
// thread, so the inner `RefCell` is never accessed concurrently. The last `Release` may run on
// another thread only after every other use has ended, which `Send` allows.
unsafe impl<T> Send for ApartmentCell<T> {}
// SAFETY: as above, there are never two threads using the value at the same time.
unsafe impl<T> Sync for ApartmentCell<T> {}

impl<T> ApartmentCell<T> {
    /// Wraps a value.
    pub(crate) fn new(value: T) -> Self {
        ApartmentCell(RefCell::new(value))
    }

    /// Mutable access, for as long as the returned guard lives. Keep it short: never across a
    /// call into Windows.
    pub(crate) fn borrow_mut(&self) -> RefMut<'_, T> {
        self.0.borrow_mut()
    }

    /// A copy of the value (for COM interfaces: one more reference), without keeping a borrow.
    pub(crate) fn get(&self) -> T
    where
        T: Clone,
    {
        self.0.borrow().clone()
    }
}

/// This DLL's module handle, saved by [`DllMain`] (needed for its own path and its icons).
static MODULE: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());

/// How many MinuxKey objects (and `LockServer` locks) are alive, for [`DllCanUnloadNow`].
static LIVE_OBJECTS: AtomicUsize = AtomicUsize::new(0);

/// Counts one live object while it exists: put one in every COM object MinuxKey creates.
pub(crate) struct DllRef;

impl DllRef {
    /// Counts a new object.
    pub(crate) fn new() -> Self {
        LIVE_OBJECTS.fetch_add(1, Ordering::SeqCst);
        DllRef
    }
}

impl DllRef {
    /// A count taken by an earlier `LockServer(TRUE)` (whose `DllRef` was forgotten), so that
    /// dropping it gives the count back.
    pub(crate) fn unlocked() -> Self {
        DllRef
    }
}

impl Drop for DllRef {
    fn drop(&mut self) {
        LIVE_OBJECTS.fetch_sub(1, Ordering::SeqCst);
    }
}

/// This DLL's module handle.
pub(crate) fn module() -> HMODULE {
    HMODULE(MODULE.load(Ordering::SeqCst))
}

/// The full path of this DLL, as UTF-16 without the terminating zero.
pub(crate) fn module_path() -> windows_core::Result<Vec<u16>> {
    let mut buffer = vec![0u16; 1024];
    loop {
        // SAFETY: `buffer` is a valid, writable slice; Windows writes at most its length.
        let len = unsafe { GetModuleFileNameW(Some(module()), &mut buffer) } as usize;
        if len == 0 {
            return Err(windows_core::Error::from_thread());
        }
        if len < buffer.len() {
            buffer.truncate(len);
            return Ok(buffer);
        }
        // Truncated: the path is longer than the buffer. Try again with more room.
        buffer.resize(buffer.len() * 2, 0);
    }
}

/// Windows calls this when the DLL is loaded into (or unloaded from) a process.
///
/// # Safety
/// Called by the Windows loader only, with a valid module handle.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllMain(
    module: HINSTANCE,
    reason: u32,
    _reserved: *mut c_void,
) -> BOOL {
    if reason == DLL_PROCESS_ATTACH {
        MODULE.store(module.0, Ordering::SeqCst);
    }
    BOOL::from(true)
}

/// COM asks for the factory that creates objects of class `clsid`.
///
/// # Safety
/// Called by COM with valid pointers: `clsid` and `iid` point to GUIDs, `out` to writable
/// storage for one interface pointer.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllGetClassObject(
    clsid: *const GUID,
    iid: *const GUID,
    out: *mut *mut c_void,
) -> HRESULT {
    if clsid.is_null() || iid.is_null() || out.is_null() {
        return E_POINTER;
    }
    // SAFETY: checked non-null above; COM passes valid pointers (this function's contract).
    unsafe { *out = std::ptr::null_mut() };
    // SAFETY: as above.
    if unsafe { *clsid } != CLSID_MINUXKEY {
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    let factory: IClassFactory = class_factory::ClassFactory::new().into();
    // SAFETY: `iid` and `out` are valid (checked above); `query` writes an interface pointer of
    // type `*iid` (with a reference added) or null.
    unsafe { factory.query(iid, out) }
}

/// COM asks whether the DLL may be unloaded: only when none of its objects are alive.
#[unsafe(no_mangle)]
pub extern "system" fn DllCanUnloadNow() -> HRESULT {
    if LIVE_OBJECTS.load(Ordering::SeqCst) == 0 {
        S_OK
    } else {
        S_FALSE
    }
}

/// `regsvr32 minuxkey.dll`: registers MinuxKey (research R4).
#[unsafe(no_mangle)]
pub extern "system" fn DllRegisterServer() -> HRESULT {
    match register::register() {
        Ok(()) => S_OK,
        Err(err) => err.code(),
    }
}

/// `regsvr32 /u minuxkey.dll`: removes everything [`DllRegisterServer`] added.
#[unsafe(no_mangle)]
pub extern "system" fn DllUnregisterServer() -> HRESULT {
    match register::unregister() {
        Ok(()) => S_OK,
        Err(err) => err.code(),
    }
}

/// `rundll32 minuxkey.dll,ActivateForSession`: switches the whole sign-in session to MinuxKey.
/// Run at sign-in only when the user chose MinuxKey as their default keyboard (research R10).
///
/// `rundll32` calls a function with exactly this shape (window, instance, command line, show
/// flag); MinuxKey uses none of them. Errors are ignored: there's no window to report them in,
/// and the worst case is that Windows' own choice stays, as without this.
#[unsafe(no_mangle)]
pub extern "system" fn ActivateForSession(
    _window: *mut c_void,
    _instance: *mut c_void,
    _command_line: *const u8,
    _show: i32,
) {
    let _ = register::activate_for_session();
}
