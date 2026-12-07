//! The settings, shared by every app and kept across sign-outs (012 research R8): on/off, input
//! method and tone style, and since 020 the engine options restore, mark placement and
//! split-vowel tone target (specs/020-engine-options-windows-linux/research.md, R2).
//!
//! MinuxKey runs inside each app separately, so a choice made in one app (the on/off shortcut, or
//! the menu) has to reach the others. TSF *global compartments* do that: small numbers that
//! Windows shares with every process of the user's session, and that tell every MinuxKey
//! instance when they change (`ITfCompartmentEventSink::OnChange`, on the text service).
//!
//! The registry (`HKCU\Software\MinuxKey`) keeps the same choices after a sign-out. It is read
//! only when a compartment is still unset (the first app after sign-in), and written when the
//! user changes something. A failed write (some sandboxed apps may not write there) is ignored:
//! the compartment still carries the change for this session.
//!
//! The key path never touches the registry (constitution VI). Only these six values are ever
//! stored (012 FR-011, 020 FR-007).

use minuxkey_core::Config;
use minuxkey_frontend::settings::Settings;
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_DWORD, REG_SZ, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegGetValueW,
    RegSetKeyValueW,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::TextServices::{
    ITfCompartment, ITfCompartmentEventSink, ITfCompartmentEventSink_Impl, ITfSource, ITfThreadMgr,
};
use windows_core::{GUID, HSTRING, IUnknownImpl, Interface, Result};

use super::tip::TextService_Impl;
use super::{
    GUID_COMPARTMENT_ENABLED, GUID_COMPARTMENT_METHOD, GUID_COMPARTMENT_PLACEMENT,
    GUID_COMPARTMENT_RESTORE, GUID_COMPARTMENT_SPLIT_TONE, GUID_COMPARTMENT_TONE,
};
use crate::settings_store as store;

/// The settings as loaded when MinuxKey starts in an app.
pub(super) struct Loaded {
    /// Vietnamese on or off.
    pub(super) enabled: bool,
    /// The input method and tone style.
    pub(super) config: Config,
}

/// Our six global compartments and the sink registrations on them. `Clone` is cheap (COM
/// references): callers take a copy out of the state so they never hold a borrow while calling
/// into Windows, which may call us back (`OnChange`).
#[derive(Clone)]
pub(super) struct Compartments {
    client_id: u32,
    enabled: ITfCompartment,
    method: ITfCompartment,
    tone: ITfCompartment,
    restore: ITfCompartment,
    placement: ITfCompartment,
    split_tone: ITfCompartment,
    /// Where our `OnChange` sink is registered, to unregister it on deactivation.
    sinks: Vec<(ITfSource, u32)>,
}

impl Compartments {
    /// Opens the compartments and listens for changes made by any MinuxKey instance.
    pub(super) fn advise(
        service: &TextService_Impl,
        thread_mgr: &ITfThreadMgr,
        client_id: u32,
    ) -> Result<Compartments> {
        // SAFETY: plain COM calls on valid interfaces.
        let global = unsafe { thread_mgr.GetGlobalCompartment() }?;
        let open = |guid: &GUID| -> Result<ITfCompartment> {
            // SAFETY: `guid` points to one of our constants.
            unsafe { global.GetCompartment(guid) }
        };
        let mut compartments = Compartments {
            client_id,
            enabled: open(&GUID_COMPARTMENT_ENABLED)?,
            method: open(&GUID_COMPARTMENT_METHOD)?,
            tone: open(&GUID_COMPARTMENT_TONE)?,
            restore: open(&GUID_COMPARTMENT_RESTORE)?,
            placement: open(&GUID_COMPARTMENT_PLACEMENT)?,
            split_tone: open(&GUID_COMPARTMENT_SPLIT_TONE)?,
            sinks: Vec::new(),
        };
        let sink: ITfCompartmentEventSink = service.to_interface();
        for compartment in [
            &compartments.enabled,
            &compartments.method,
            &compartments.tone,
            &compartments.restore,
            &compartments.placement,
            &compartments.split_tone,
        ] {
            let source: ITfSource = compartment.cast()?;
            // SAFETY: registering our own sink; unregistered in `unadvise`.
            let cookie = unsafe { source.AdviseSink(&ITfCompartmentEventSink::IID, &sink) }?;
            compartments.sinks.push((source, cookie));
        }
        Ok(compartments)
    }

    /// Stops listening (called on deactivation).
    pub(super) fn unadvise(&self) {
        for (source, cookie) in &self.sinks {
            // SAFETY: unregistering a sink we registered with this cookie.
            let _ = unsafe { source.UnadviseSink(*cookie) };
        }
    }

    /// The current settings. A compartment that nobody has set yet (the first app after
    /// sign-in) is filled from the registry, so every other app sees the same values.
    pub(super) fn load(&self) -> Loaded {
        let enabled = match store::enabled_from_compartment(get(&self.enabled)) {
            Some(enabled) => enabled,
            None => {
                let enabled = store::enabled_from_registry(read_dword(store::ENABLED_VALUE));
                set(
                    &self.enabled,
                    self.client_id,
                    store::enabled_to_compartment(enabled),
                );
                enabled
            }
        };
        let shared = self.shared();
        let settings = if shared.all_set() {
            shared.or(Settings::DEFAULT)
        } else {
            // The first app after sign-in (or after an update added a setting): read the
            // registry, keep any value another app already set, and share the result.
            let saved = store::settings_from_registry(read_string);
            let settings = shared.or(saved);
            self.publish_settings(settings);
            settings
        };
        Loaded {
            enabled,
            config: settings.config(),
        }
    }

    /// The mode in the on/off compartment, if set.
    pub(super) fn enabled(&self) -> Option<bool> {
        store::enabled_from_compartment(get(&self.enabled))
    }

    /// The settings in their compartments (defaults for unset ones).
    pub(super) fn settings(&self) -> Settings {
        self.shared().or(Settings::DEFAULT)
    }

    /// What the five settings compartments hold right now; `None` for an unset one.
    fn shared(&self) -> Shared {
        Shared {
            method: store::method_from_compartment(get(&self.method)),
            tone_style: store::tone_style_from_compartment(get(&self.tone)),
            restore: store::restore_from_compartment(get(&self.restore)),
            placement: store::placement_from_compartment(get(&self.placement)),
            split_tone: store::split_tone_from_compartment(get(&self.split_tone)),
        }
    }

    /// The user switched Vietnamese on or off: tell every app, and remember it.
    pub(super) fn save_enabled(&self, enabled: bool) {
        set(
            &self.enabled,
            self.client_id,
            store::enabled_to_compartment(enabled),
        );
        write_dword(store::ENABLED_VALUE, store::enabled_to_registry(enabled));
    }

    /// The user changed a setting from the menu: tell every app, and remember it.
    pub(super) fn save_settings(&self, settings: Settings) {
        self.publish_settings(settings);
        for (name, value) in store::settings_to_registry(settings) {
            write_string(name, value);
        }
    }

    fn publish_settings(&self, settings: Settings) {
        let numbers = [
            (&self.method, store::method_to_compartment(settings.method)),
            (
                &self.tone,
                store::tone_style_to_compartment(settings.tone_style),
            ),
            (
                &self.restore,
                store::restore_to_compartment(settings.restore),
            ),
            (
                &self.placement,
                store::placement_to_compartment(settings.placement),
            ),
            (
                &self.split_tone,
                store::split_tone_to_compartment(settings.split_tone),
            ),
        ];
        for (compartment, number) in numbers {
            set(compartment, self.client_id, number);
        }
    }
}

/// The five settings as their compartments hold them: `None` where a compartment is unset.
struct Shared {
    method: Option<minuxkey_core::InputMethod>,
    tone_style: Option<minuxkey_core::ToneStyle>,
    restore: Option<bool>,
    placement: Option<minuxkey_core::MarkPlacement>,
    split_tone: Option<minuxkey_core::SplitToneTarget>,
}

impl Shared {
    /// Whether every compartment holds a value (no need to read the registry).
    fn all_set(&self) -> bool {
        self.method.is_some()
            && self.tone_style.is_some()
            && self.restore.is_some()
            && self.placement.is_some()
            && self.split_tone.is_some()
    }

    /// The shared values, with `fallback`'s for the unset ones.
    fn or(&self, fallback: Settings) -> Settings {
        Settings {
            method: self.method.unwrap_or(fallback.method),
            tone_style: self.tone_style.unwrap_or(fallback.tone_style),
            restore: self.restore.unwrap_or(fallback.restore),
            placement: self.placement.unwrap_or(fallback.placement),
            split_tone: self.split_tone.unwrap_or(fallback.split_tone),
        }
    }
}

impl ITfCompartmentEventSink_Impl for TextService_Impl {
    /// A MinuxKey instance (this one or another app's) changed a setting: follow it from the
    /// next word, as on macOS. The word in progress is left alone.
    fn OnChange(&self, guid: *const GUID) -> Result<()> {
        if guid.is_null() {
            return Ok(());
        }
        // SAFETY: checked non-null; TSF passes the GUID of the compartment that changed.
        let guid = unsafe { *guid };
        let Some(compartments) = self.compartments() else {
            return Ok(());
        };
        let (enabled, settings) = (compartments.enabled(), compartments.settings());
        if guid == GUID_COMPARTMENT_ENABLED {
            if let Some(enabled) = enabled {
                self.show_enabled(enabled);
            }
        } else if [
            GUID_COMPARTMENT_METHOD,
            GUID_COMPARTMENT_TONE,
            GUID_COMPARTMENT_RESTORE,
            GUID_COMPARTMENT_PLACEMENT,
            GUID_COMPARTMENT_SPLIT_TONE,
        ]
        .contains(&guid)
        {
            self.state.borrow_mut().config = settings.config();
        }
        Ok(())
    }
}

impl TextService_Impl {
    /// Switches Vietnamese on or off here and in every app, and remembers it.
    pub(super) fn set_enabled(&self, enabled: bool) {
        self.show_enabled(enabled);
        if let Some(compartments) = self.compartments() {
            compartments.save_enabled(enabled);
        }
    }

    /// Uses `settings` from the next word, here and in every app, and remembers them.
    pub(super) fn set_settings(&self, settings: Settings) {
        self.state.borrow_mut().config = settings.config();
        if let Some(compartments) = self.compartments() {
            compartments.save_settings(settings);
        }
    }

    /// A copy of the compartments (see [`Compartments`] on why a copy).
    fn compartments(&self) -> Option<Compartments> {
        self.state.borrow_mut().compartments.clone()
    }

    /// The current settings (from this instance's engine configuration).
    pub(super) fn current_settings(&self) -> Settings {
        let config = self.state.borrow_mut().config;
        Settings {
            method: config.method,
            tone_style: config.tone_style,
            restore: config.restore,
            placement: config.placement,
            split_tone: config.split_tone,
        }
    }

    /// Updates this instance's mode and its VI/EN icon (without saving anything).
    fn show_enabled(&self, enabled: bool) {
        let indicator = {
            let mut state = self.state.borrow_mut();
            state.enabled = enabled;
            state.indicator.clone()
        };
        if let Some(indicator) = indicator {
            indicator.show(enabled);
        }
    }
}

/// A compartment's number (`0` = unset, also when it can't be read).
fn get(compartment: &ITfCompartment) -> u32 {
    // SAFETY: plain COM call on a valid interface.
    match unsafe { compartment.GetValue() } {
        // An unset compartment holds an empty VARIANT, which doesn't convert: unset.
        Ok(value) => i32::try_from(&value).map_or(store::UNSET, |n| n as u32),
        Err(_) => store::UNSET,
    }
}

/// Sets a compartment's number. A failure only means other apps won't follow this change.
fn set(compartment: &ITfCompartment, client_id: u32, value: u32) {
    // `as i32` keeps the bits; compartments hold 32-bit integers.
    let value = VARIANT::from(value as i32);
    // SAFETY: valid interface; `value` lives for the call.
    let _ = unsafe { compartment.SetValue(client_id, &value) };
}

fn read_dword(name: &str) -> Option<u32> {
    let (key, name) = (HSTRING::from(store::REGISTRY_KEY), HSTRING::from(name));
    let mut value = 0u32;
    let mut size = size_of::<u32>() as u32;
    // SAFETY: zero-terminated names; `value` and `size` are writable and match.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &key,
            &name,
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut value).cast()),
            Some(&mut size),
        )
    };
    (status == ERROR_SUCCESS).then_some(value)
}

fn read_string(name: &str) -> Option<String> {
    let (key, name) = (HSTRING::from(store::REGISTRY_KEY), HSTRING::from(name));
    // Our values are short ("telex", "new"): 64 UTF-16 units is plenty; longer means not ours.
    let mut buffer = [0u16; 64];
    let mut size = size_of_val(&buffer) as u32;
    // SAFETY: zero-terminated names; `buffer` and `size` are writable and match.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &key,
            &name,
            RRF_RT_REG_SZ,
            None,
            Some(buffer.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    if status != ERROR_SUCCESS {
        return None;
    }
    // `size` is in bytes and includes the terminating zero.
    let len = (size as usize / 2).saturating_sub(1).min(buffer.len());
    String::from_utf16(&buffer[..len]).ok()
}

fn write_dword(name: &str, value: u32) {
    let (key, name) = (HSTRING::from(store::REGISTRY_KEY), HSTRING::from(name));
    // SAFETY: zero-terminated names; `value` is valid for the call and `cbdata` is its size.
    // `RegSetKeyValueW` creates the key if needed. A failure is ignored (module docs).
    let _ = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &key,
            &name,
            REG_DWORD.0,
            Some((&raw const value).cast()),
            size_of::<u32>() as u32,
        )
    };
}

fn write_string(name: &str, value: &str) {
    let (key, name) = (HSTRING::from(store::REGISTRY_KEY), HSTRING::from(name));
    let data: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: zero-terminated names; `data` is valid for the call and `cbdata` is its size in
    // bytes (with the terminating zero). A failure is ignored (module docs).
    let _ = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &key,
            &name,
            REG_SZ.0,
            Some(data.as_ptr().cast()),
            (data.len() * 2) as u32,
        )
    };
}
