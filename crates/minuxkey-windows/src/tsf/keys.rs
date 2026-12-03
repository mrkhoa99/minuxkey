//! Key presses (research R6, contracts/tip.md "Behavior"): `ITfKeyEventSink` on the text service.
//!
//! For every key, TSF first *asks* (`OnTestKeyDown`: "would you eat this key?") and, if we say
//! yes, then *delivers* it (`OnKeyDown`), where we may still let it through to the app. The real
//! work happens in `OnKeyDown`: [`keymap::classify`] turns the key into a `KeyInput`, the shared
//! `Session` decides, and `composition.rs` writes the result.
//!
//! The modifier keys (Ctrl, Shift, Alt, Win) are never eaten; they only feed the toggle
//! detector, which recognizes Ctrl+Shift pressed and released alone (FR-008). They feed it from
//! all four callbacks: most apps let TSF ask first (`OnTestKey…`), but Chromium apps (Chrome,
//! Edge, Electron apps) deliver keys straight to `OnKeyDown`/`OnKeyUp` (device test,
//! 2026-12-03). The detector only looks at which modifiers are held, so seeing the same change
//! twice does no harm.
//!
//! Nothing here logs or stores keys (constitution IV), and nothing blocks (constitution VI).

use std::sync::OnceLock;
use std::time::Instant;

use minuxkey_frontend::session::KeyInput;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, GetKeyboardLayout, GetKeyboardState, ToUnicodeEx, VK_CONTROL, VK_LWIN, VK_MENU,
    VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::TextServices::{ITfContext, ITfKeyEventSink_Impl};
use windows_core::{BOOL, GUID, Ref, Result};

use super::tip::TextService_Impl;
use crate::keymap::{self, Modifiers};

impl ITfKeyEventSink_Impl for TextService_Impl {
    fn OnSetFocus(&self, _foreground: BOOL) -> Result<()> {
        self.state.borrow_mut().toggle.cancel();
        Ok(())
    }

    fn OnTestKeyDown(
        &self,
        context: Ref<ITfContext>,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> Result<BOOL> {
        let vk = virtual_key(wparam);
        if keymap::is_modifier(vk) {
            // TSF won't call `OnKeyDown` for a key we don't claim here, so the toggle detector
            // gets the modifier change now. It never eats the key.
            self.modifier_changed(context.as_ref(), vk, true);
            return Ok(BOOL::from(false));
        }
        self.state.borrow_mut().toggle.cancel();
        let key = classify(wparam, lparam);
        let state = self.state.borrow_mut();
        if !state.enabled {
            return Ok(BOOL::from(false));
        }
        let composing = state.composition.is_some();
        // Claim letters and digits (the session may still let one through), and every other key
        // while a word is on screen: the word must be committed before the app sees the key.
        let claim = match key {
            KeyInput::Char(_) => true,
            KeyInput::Backspace | KeyInput::Other => composing,
            KeyInput::Toggle => false,
        };
        Ok(BOOL::from(claim))
    }

    fn OnKeyDown(&self, context: Ref<ITfContext>, wparam: WPARAM, lparam: LPARAM) -> Result<BOOL> {
        let vk = virtual_key(wparam);
        if keymap::is_modifier(vk) {
            // Chromium apps call this without asking `OnTestKeyDown` first (see the top).
            self.modifier_changed(context.as_ref(), vk, true);
            return Ok(BOOL::from(false));
        }
        self.state.borrow_mut().toggle.cancel();
        let key = classify(wparam, lparam);
        let response = {
            let mut state = self.state.borrow_mut();
            let (enabled, config) = (state.enabled, state.config);
            state.session.handle(key, enabled, config)
        };
        if let Some(context) = context.as_ref() {
            self.apply(context, response.actions)?;
        }
        Ok(BOOL::from(response.consumed))
    }

    fn OnTestKeyUp(
        &self,
        context: Ref<ITfContext>,
        wparam: WPARAM,
        _lparam: LPARAM,
    ) -> Result<BOOL> {
        let vk = virtual_key(wparam);
        if keymap::is_modifier(vk) {
            self.modifier_changed(context.as_ref(), vk, false);
        }
        Ok(BOOL::from(false))
    }

    fn OnKeyUp(&self, context: Ref<ITfContext>, wparam: WPARAM, _lparam: LPARAM) -> Result<BOOL> {
        // Chromium apps call this without asking `OnTestKeyUp` first (see the top).
        let vk = virtual_key(wparam);
        if keymap::is_modifier(vk) {
            self.modifier_changed(context.as_ref(), vk, false);
        }
        Ok(BOOL::from(false))
    }

    fn OnPreservedKey(&self, _context: Ref<ITfContext>, _guid: *const GUID) -> Result<BOOL> {
        Ok(BOOL::from(false))
    }
}

impl TextService_Impl {
    /// A modifier key went down or up. If that completes Ctrl+Shift pressed and released alone,
    /// switch Vietnamese on or off (committing the word in progress first, as on macOS).
    fn modifier_changed(&self, context: Option<&ITfContext>, vk: u16, down: bool) {
        let modifiers = current_modifiers(vk, down).for_toggle();
        let fired = self
            .state
            .borrow_mut()
            .toggle
            .modifiers_changed(modifiers, seconds_now());
        if fired {
            let _ = self.toggle(context);
        }
    }

    /// Ctrl+Shift, or a click on the VI/EN item: commit the word, then flip the mode.
    pub(super) fn toggle(&self, context: Option<&ITfContext>) -> Result<()> {
        let response = {
            let mut state = self.state.borrow_mut();
            let (enabled, config) = (state.enabled, state.config);
            state.session.handle(KeyInput::Toggle, enabled, config)
        };
        if let Some(context) = context {
            self.apply(context, response.actions)?;
        } else {
            self.commit()?;
        }
        if response.toggled {
            let enabled = !self.state.borrow_mut().enabled;
            self.set_enabled(enabled);
        }
        Ok(())
    }
}

/// The virtual-key code in a key event's `WPARAM`.
fn virtual_key(wparam: WPARAM) -> u16 {
    // Virtual-key codes fit in the low 16 bits; `as` keeps exactly those.
    (wparam.0 & 0xFFFF) as u16
}

/// Classifies a key press with what it types on the current keyboard layout.
fn classify(wparam: WPARAM, lparam: LPARAM) -> KeyInput {
    let vk = virtual_key(wparam);
    keymap::classify(vk, typed_char(vk, lparam), current_modifiers(vk, true))
}

/// The character this key types right now (Shift and Caps Lock applied), if exactly one.
fn typed_char(vk: u16, lparam: LPARAM) -> Option<char> {
    let mut keys = [0u8; 256];
    // SAFETY: `keys` is the 256-byte array the API requires.
    unsafe { GetKeyboardState(&mut keys) }.ok()?;
    // Bits 16–23 of a key message's `LPARAM` are the hardware scan code.
    let scan_code = ((lparam.0 >> 16) & 0xFF) as u32;
    let mut buffer = [0u16; 4];
    // SAFETY: valid buffers for the call. Flag 4: don't change the keyboard state (so dead keys
    // keep working in the app, Windows 10 1607+). Layout of the current thread.
    let count = unsafe {
        ToUnicodeEx(
            u32::from(vk),
            scan_code,
            &keys,
            &mut buffer,
            4,
            Some(GetKeyboardLayout(0)),
        )
    };
    match count {
        1 => char::from_u32(u32::from(buffer[0])),
        _ => None,
    }
}

/// Which modifiers are held, with `vk` (if it is a modifier) counted as `down`. Windows' own key
/// state may not include the key being reported yet.
fn current_modifiers(vk: u16, down: bool) -> Modifiers {
    let held = |key: u16| -> bool {
        // SAFETY: plain query of this thread's key state. The high bit (a negative value) means
        // "held".
        unsafe { GetKeyState(i32::from(key)) < 0 }
    };
    let is = |keys: &[u16]| keys.contains(&vk);
    let pick = |keys: &[u16], generic: u16| if is(keys) { down } else { held(generic) };
    Modifiers {
        ctrl: pick(&[VK_CONTROL.0, 0xA2, 0xA3], VK_CONTROL.0),
        shift: pick(&[VK_SHIFT.0, 0xA0, 0xA1], VK_SHIFT.0),
        alt: pick(&[VK_MENU.0, 0xA4, 0xA5], VK_MENU.0),
        win: if is(&[VK_LWIN.0, VK_RWIN.0]) {
            down
        } else {
            held(VK_LWIN.0) || held(VK_RWIN.0)
        },
    }
}

/// Seconds since MinuxKey was first used in this process: a steady clock for the toggle's time
/// limit.
fn seconds_now() -> f64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}
