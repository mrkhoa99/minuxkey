//! The engine object IBus talks to, one per text field (data-model.md "Engine",
//! contracts/ibus-dbus.md "Engine").
//!
//! `#[zbus::interface]` is an *attribute macro*: it reads the `impl` block below and writes the
//! D-Bus plumbing for it (introspection data, decoding the arguments of each incoming call,
//! encoding the reply). Each Rust method becomes a D-Bus method with the PascalCase name
//! (`process_key_event` → `ProcessKeyEvent`); `#[zbus(signal)]` methods have no body: calling
//! one sends that signal.
//!
//! The methods are `async fn`: zbus runs them on its own executor thread. `.await` marks where a
//! method waits for something (sending a signal); nothing here waits for the disk or holds a lock
//! across an `.await` (constitution VI).
//!
//! Privacy: nothing typed is logged; error messages only name what failed.

use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use minuxkey_frontend::session::{ClientAction, KeyInput, Session};
use minuxkey_frontend::settings::Settings;
use minuxkey_frontend::toggle::ToggleDetector;
use zbus::object_server::SignalEmitter;
use zbus::zvariant::{OwnedObjectPath, Value};
use zbus::{Connection, interface};

use super::{notify, wire};
use crate::keymap;
use crate::props::{self, Change, Prop};
use crate::settings_store::Stored;

/// IBus's `IBUS_ENGINE_PREEDIT_COMMIT`: when the field loses focus or is reset (a click elsewhere
/// in the text), IBus or the app commits the underlined word itself. An engine can't do it then:
/// IBus drops text an engine sends after the focus has gone (research R6, found in the 014
/// container test). So the word is committed as shown, without the restore check (004).
const PREEDIT_COMMIT: u32 = 1;
/// IBus's `IBUS_INPUT_PURPOSE_PASSWORD` and `IBUS_INPUT_PURPOSE_PIN` (research R7).
const PURPOSE_PASSWORD: u32 = 8;
const PURPOSE_PIN: u32 = 9;

/// `true` for fields whose text must stay hidden: MinuxKey stays out of the way there (FR-011).
pub fn is_secret_purpose(purpose: u32) -> bool {
    matches!(purpose, PURPOSE_PASSWORD | PURPOSE_PIN)
}

/// What every engine in this process shares: the mode and the settings, plus where to save them.
///
/// `Arc<Mutex<…>>`: `Arc` ("atomically reference-counted") lets several engines own the same
/// value; `Mutex` lets only one of them change it at a time. It is locked only to copy or set
/// these few bytes, never while waiting for anything.
#[derive(Debug)]
pub struct Shared {
    stored: Mutex<Stored>,
    writer: Sender<Stored>,
    /// Time zero for the toggle's 0.6 s limit (IBus key events carry no time).
    epoch: Instant,
    /// Log what IBus tells each engine (focus, purpose; never keys): `~/.config/minuxkey/trace`
    /// exists. For diagnosing; read with `journalctl -b -t minuxkey`.
    trace: bool,
}

impl Shared {
    /// Shared state starting from the saved settings.
    pub fn new(stored: Stored, writer: Sender<Stored>, trace: bool) -> Arc<Self> {
        Arc::new(Shared {
            stored: Mutex::new(stored),
            writer,
            epoch: Instant::now(),
            trace,
        })
    }

    /// Tracing is on.
    pub fn trace(&self) -> bool {
        self.trace
    }

    /// The current mode and settings (a copy).
    fn get(&self) -> Stored {
        // A `Mutex` is "poisoned" if a thread panicked while holding it. The data (two enums and a
        // bool) can't be half-written, so carry on with it instead of failing.
        *self.stored.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Changes the mode or settings, then asks the writer thread to save them.
    fn update(&self, change: impl FnOnce(&mut Stored)) -> Stored {
        let new = {
            let mut stored = self.stored.lock().unwrap_or_else(PoisonError::into_inner);
            change(&mut stored);
            *stored
        }; // the lock is released here, at the end of the block
        // Fails only if the writer thread is gone; then settings just aren't saved.
        let _ = self.writer.send(new);
        new
    }
}

/// One IBus engine: the word in progress in one text field.
pub struct Engine {
    session: Session,
    toggle: ToggleDetector,
    /// A preedit is visible and must be hidden when the word is committed.
    preedit_shown: bool,
    /// The field's input purpose (`ContentType`).
    purpose: u32,
    hints: u32,
    shared: Arc<Shared>,
    /// The number in the engine's object path, for the trace.
    id: u32,
    /// The trace has logged the first key since the last focus-in or content type.
    key_traced: bool,
}

impl Engine {
    /// A new engine with an empty word.
    pub fn new(shared: Arc<Shared>, id: u32) -> Self {
        let engine = Engine {
            session: Session::new(),
            toggle: ToggleDetector::default(),
            preedit_shown: false,
            purpose: 0,
            hints: 0,
            shared,
            id,
            key_traced: false,
        };
        engine.trace("created");
        engine
    }

    /// Logs an event when tracing is on. Only event names and numbers: never a key or text.
    fn trace(&self, event: &str) {
        if self.shared.trace {
            crate::log::info(&format!("engine {}: {event}", self.id));
        }
    }

    /// Traces how the first key after a focus-in was handled (not which key).
    fn trace_first_key(&mut self, how: &str) {
        if self.shared.trace && !std::mem::replace(&mut self.key_traced, true) {
            self.trace(&format!("first key: {how} (purpose {})", self.purpose));
        }
    }

    /// Sends the session's actions to IBus, in order (data-model "Applying ClientActions").
    async fn apply(&mut self, emitter: &SignalEmitter<'_>, actions: Vec<ClientAction>) {
        for action in actions {
            let sent = match action {
                ClientAction::SetMarked(word) if word.is_empty() => {
                    self.hide_preedit(emitter).await
                }
                ClientAction::SetMarked(word) => {
                    self.preedit_shown = true;
                    match wire::underlined_text(&word) {
                        Ok(text) => {
                            let cursor = wire::char_count(&word);
                            emitter
                                .update_preedit_text(
                                    Value::Structure(text),
                                    cursor,
                                    true,
                                    PREEDIT_COMMIT,
                                )
                                .await
                        }
                        Err(error) => Err(error.into()),
                    }
                }
                ClientAction::Insert(word) => {
                    // Hide the underlined word first, so the app never shows both.
                    let hidden = self.hide_preedit(emitter).await;
                    match wire::text(&word) {
                        Ok(text) => hidden.and(emitter.commit_text(Value::Structure(text)).await),
                        Err(error) => Err(error.into()),
                    }
                }
            };
            report(sent);
        }
    }

    /// Removes the preedit, if one is shown.
    async fn hide_preedit(&mut self, emitter: &SignalEmitter<'_>) -> zbus::Result<()> {
        if !std::mem::take(&mut self.preedit_shown) {
            return Ok(());
        }
        let empty = wire::text("")?;
        emitter
            .update_preedit_text(Value::Structure(empty), 0, false, PREEDIT_COMMIT)
            .await
    }

    /// Commits the word in progress (a password field starts).
    async fn commit(&mut self, emitter: &SignalEmitter<'_>) {
        let response = self.session.commit();
        self.apply(emitter, response.actions).await;
        // A word that was only shown (never committed) must not stay on screen either.
        report(self.hide_preedit(emitter).await);
    }

    /// Turns Vietnamese on or off: commits the word, flips the shared mode, updates the indicator.
    async fn toggle_mode(&mut self, emitter: &SignalEmitter<'_>) {
        let stored = self.shared.get();
        let response =
            self.session
                .handle(KeyInput::Toggle, stored.enabled, stored.settings.config());
        self.apply(emitter, response.actions).await;
        let new = self.shared.update(|s| s.enabled = !s.enabled);
        self.update_props(emitter, &[props::input_mode(new.enabled)])
            .await;
    }

    /// A new input method or tone style. The word in progress keeps its settings (the shared
    /// session applies new settings only between words).
    async fn change_settings(&mut self, emitter: &SignalEmitter<'_>, settings: Settings) {
        let new = self.shared.update(|s| s.settings = settings);
        let mut changed: Vec<Prop> = props::method_items(new.settings).into();
        changed.extend(props::tone_items(new.settings));
        self.update_props(emitter, &changed).await;
    }

    /// Sends the whole menu (the indicator belongs to the focused engine).
    async fn register_props(&self, emitter: &SignalEmitter<'_>) {
        let stored = self.shared.get();
        let sent = match wire::prop_list(&props::menu(stored.enabled, stored.settings)) {
            Ok(list) => emitter.register_properties(Value::Structure(list)).await,
            Err(error) => Err(error.into()),
        };
        report(sent);
    }

    /// Sends the changed menu items.
    async fn update_props(&self, emitter: &SignalEmitter<'_>, changed: &[Prop]) {
        for prop in changed {
            let sent = match wire::property(prop) {
                Ok(p) => emitter.update_property(Value::Structure(p)).await,
                Err(error) => Err(error.into()),
            };
            report(sent);
        }
    }

    /// IBus or the app took care of the word in progress (it committed the shown text): start
    /// over without sending anything.
    fn forget_word(&mut self) {
        self.toggle.cancel();
        self.session.cancel();
        self.preedit_shown = false;
    }

    /// A Control/Shift/Alt/… press or release: only the on/off shortcut cares (key table rows
    /// 1–2).
    async fn modifier_event(&mut self, emitter: &SignalEmitter<'_>, keyval: u32, state: u32) {
        // Caps Lock changes no held modifier, but Ctrl+Shift+Caps Lock is not the bare toggle.
        if keyval == keymap::KEY_CAPS_LOCK {
            self.toggle.cancel();
            return;
        }
        let modifiers = keymap::modifiers_after(keyval, state);
        let now = self.shared.epoch.elapsed().as_secs_f64();
        if self.toggle.modifiers_changed(modifiers, now) {
            self.toggle_mode(emitter).await;
        }
    }
}

/// Reports a failure to talk to IBus on stderr. Never includes text: errors only say what kind of
/// D-Bus problem happened.
fn report(result: zbus::Result<()>) {
    if let Err(error) = result {
        crate::log::error(&format!("IBus signal failed: {error}"));
    }
}

// `spawn = false`: zbus otherwise runs each incoming call as its own task, and two calls that
// arrive close together (IBus doesn't wait for one key's reply before sending the next) could
// then be handled out of order, scrambling the word. With it, calls run one at a time, in order.
#[interface(name = "org.freedesktop.IBus.Engine", spawn = false)]
impl Engine {
    /// A key was pressed or released. `true`: MinuxKey used it and the app must not see it.
    async fn process_key_event(
        &mut self,
        keyval: u32,
        _keycode: u32,
        state: u32,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> bool {
        let secret = is_secret_purpose(self.purpose);
        if keymap::modifier_bit(keyval).is_some() {
            if !secret {
                self.modifier_event(&emitter, keyval, state).await;
            }
            return false;
        }
        if keymap::is_release(state) {
            return false;
        }
        self.toggle.cancel();
        if secret {
            self.trace_first_key("passed through, password field");
            // Row 4: a password or PIN field gets every key unchanged.
            self.commit(&emitter).await;
            return false;
        }
        // Row 5: everything else goes through the shared session.
        let stored = self.shared.get();
        let key = keymap::key_input(keyval, state);
        let response = self
            .session
            .handle(key, stored.enabled, stored.settings.config());
        // The signals go out before this method's reply, so the app gets a committed word before
        // it handles a passed-through key (research R6).
        self.apply(&emitter, response.actions).await;
        self.trace_first_key(if stored.enabled {
            "Vietnamese"
        } else {
            "English mode"
        });
        response.consumed
    }

    async fn focus_in(&mut self, #[zbus(signal_emitter)] emitter: SignalEmitter<'_>) {
        self.trace(&format!("focus in (purpose {})", self.purpose));
        self.key_traced = false;
        self.register_props(&emitter).await;
    }

    /// The field lost focus. IBus (or the app) has already committed the underlined word
    /// (`PREEDIT_COMMIT`), so MinuxKey only forgets it; committing it again would type it twice.
    fn focus_out(&mut self) {
        self.trace("focus out");
        self.forget_word();
    }

    /// The app reset the field (a click elsewhere in the text): as for `focus_out`.
    fn reset(&mut self) {
        self.trace("reset");
        self.forget_word();
    }

    async fn enable(&mut self, #[zbus(signal_emitter)] emitter: SignalEmitter<'_>) {
        self.trace("enable");
        self.register_props(&emitter).await;
    }

    /// MinuxKey was switched away from (another input source): as for `focus_out`.
    fn disable(&mut self) {
        self.trace("disable");
        self.forget_word();
    }

    /// A menu item was chosen.
    async fn property_activate(
        &mut self,
        name: &str,
        state: u32,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) {
        let current = self.shared.get().settings;
        match props::activate(name, state, current) {
            Some(Change::Toggle) => self.toggle_mode(&emitter).await,
            Some(Change::Settings(settings)) => self.change_settings(&emitter, settings).await,
            Some(Change::About) => notify::show_about(),
            None => {}
        }
    }

    // Methods IBus may call that MinuxKey doesn't need. They exist so IBus gets a normal reply
    // instead of an "unknown method" error.
    fn focus_in_id(&mut self, _object_path: &str, _client: &str) {}
    fn focus_out_id(&mut self, _object_path: &str) {}
    fn set_cursor_location(&mut self, _x: i32, _y: i32, _w: i32, _h: i32) {}
    fn set_capabilities(&mut self, _caps: u32) {}
    fn set_surrounding_text(&mut self, _text: Value<'_>, _cursor_pos: u32, _anchor_pos: u32) {}
    fn process_hand_writing_event(&mut self, _coordinates: Vec<f64>) {}
    fn cancel_hand_writing(&mut self, _n_strokes: u32) {}
    fn property_show(&mut self, _name: &str) {}
    fn property_hide(&mut self, _name: &str) {}
    fn candidate_clicked(&mut self, _index: u32, _button: u32, _state: u32) {}
    fn page_up(&mut self) {}
    fn page_down(&mut self) {}
    fn cursor_up(&mut self) {}
    fn cursor_down(&mut self) {}
    fn panel_extension_received(&mut self, _event: Value<'_>) {}
    fn panel_extension_register_keys(&mut self, _data: Value<'_>) {}

    /// The field's input purpose and hints; IBus sets this when focus moves (research R7).
    #[zbus(property(emits_changed_signal = "false"))]
    fn content_type(&self) -> (u32, u32) {
        (self.purpose, self.hints)
    }

    /// IBus sets the field's purpose and hints.
    #[zbus(property)]
    fn set_content_type(&mut self, value: (u32, u32)) {
        (self.purpose, self.hints) = value;
        self.trace(&format!(
            "content type: purpose {} hints {}",
            value.0, value.1
        ));
        self.key_traced = false;
    }

    /// MinuxKey doesn't need focus ids.
    #[zbus(property(emits_changed_signal = "false"))]
    fn focus_id(&self) -> bool {
        false
    }

    /// MinuxKey doesn't use the text around the cursor.
    #[zbus(property(emits_changed_signal = "false"))]
    fn active_surrounding_text(&self) -> bool {
        false
    }

    /// Inserts text into the field.
    #[zbus(signal)]
    async fn commit_text(emitter: &SignalEmitter<'_>, text: Value<'_>) -> zbus::Result<()>;

    /// Shows (or hides) the word being typed.
    #[zbus(signal)]
    async fn update_preedit_text(
        emitter: &SignalEmitter<'_>,
        text: Value<'_>,
        cursor_pos: u32,
        visible: bool,
        mode: u32,
    ) -> zbus::Result<()>;

    /// Sends the whole menu.
    #[zbus(signal)]
    async fn register_properties(emitter: &SignalEmitter<'_>, props: Value<'_>)
    -> zbus::Result<()>;

    /// Sends one changed menu item.
    #[zbus(signal)]
    async fn update_property(emitter: &SignalEmitter<'_>, prop: Value<'_>) -> zbus::Result<()>;
}

/// `org.freedesktop.IBus.Service` on the same path: IBus calls `Destroy` when it no longer needs
/// the engine (research R3).
pub struct Service {
    /// The engine's object path.
    pub path: OwnedObjectPath,
    /// Tracing is on (see [`Shared`]).
    pub trace: bool,
}

#[interface(name = "org.freedesktop.IBus.Service")]
impl Service {
    fn destroy(&self, #[zbus(connection)] connection: &Connection) {
        if self.trace {
            crate::log::info(&format!("{}: destroyed", self.path.as_str()));
        }
        // Removing the objects from inside a call on one of them is done afterwards, on zbus's
        // executor, so this call can finish (and reply) first.
        // `clone` here is cheap: a `Connection` is a reference-counted handle.
        let owned = connection.clone();
        let path = self.path.clone();
        let task = async move {
            let server = owned.object_server();
            report(server.remove::<Engine, _>(&path).await.map(drop));
            report(server.remove::<Service, _>(&path).await.map(drop));
        };
        connection
            .executor()
            .spawn(task, "minuxkey-destroy-engine")
            .detach();
    }
}
