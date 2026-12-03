//! `MinuxKeyController`: our subclass of `IMKInputController`, one per text field.
//!
//! IMK creates one controller per input session (text field) and calls the methods below. Each
//! controller owns a pure [`Session`]; this file only converts between Objective-C and it:
//! `NSEvent` → `KeyInput` (event.rs), and `ClientAction` → calls on the client.

use std::cell::RefCell;

use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyObject, Bool};
use objc2::{DefinedClass, define_class, msg_send};
use objc2_app_kit::{NSEvent, NSEventMask, NSEventType};
use objc2_foundation::{NSNotFound, NSObject, NSRange, NSString};
use objc2_input_method_kit::{IMKInputController, IMKServer};

use super::{event, mode, preferences, status};
use minuxkey_frontend::session::{ClientAction, KeyInput, Response, Session};
use minuxkey_frontend::toggle::ToggleDetector;

/// The controller's own data ("instance variables").
///
/// `RefCell` gives *interior mutability*: Objective-C methods only get `&self`, never
/// `&mut self`, so the values are borrowed mutably at run time with `borrow_mut()` instead.
/// IMK calls us on one thread, one call at a time, so the borrows never overlap.
pub(crate) struct Ivars {
    session: RefCell<Session>,
    /// Recognizes ⌃⇧ pressed and released alone (the on/off shortcut).
    toggle: RefCell<ToggleDetector>,
}

define_class!(
    // SAFETY:
    // - `IMKInputController` may be subclassed (that is how every input method works).
    // - We override its designated initializer `initWithServer:delegate:client:` (below), set
    //   our ivars there, and then call the superclass's version, so both are initialized.
    // - `MinuxKeyController` does not implement `Drop`.
    #[unsafe(super(IMKInputController, NSObject))]
    // The class name IMK looks up from `InputMethodServerControllerClass` in Info.plist.
    #[name = "MinuxKeyController"]
    #[ivars = Ivars]
    pub(crate) struct MinuxKeyController;

    impl MinuxKeyController {
        /// IMK creates each controller with this initializer (one per text field).
        #[unsafe(method_id(initWithServer:delegate:client:))]
        fn init_with_server(
            this: Allocated<Self>,
            server: Option<&IMKServer>,
            delegate: Option<&AnyObject>,
            client: Option<&AnyObject>,
        ) -> Option<Retained<Self>> {
            let this = this.set_ivars(Ivars {
                session: RefCell::new(Session::new()),
                toggle: RefCell::new(ToggleDetector::default()),
            });
            // SAFETY: we pass IMK's own arguments, unchanged, to the superclass's designated
            // initializer, whose signature these types match (see objc2-input-method-kit).
            unsafe { msg_send![super(this), initWithServer: server, delegate: delegate, client: client] }
        }

        /// Called by IMK for every event in the text field. Returns YES if we used the event.
        ///
        /// The `#[unsafe(method(...))]` attribute promises that this Rust signature matches what
        /// Objective-C sends: `- (BOOL)handleEvent:(NSEvent *)event client:(id)sender`.
        /// `Bool` is Objective-C's `BOOL`, which is not always the same as Rust's `bool`.
        #[unsafe(method(handleEvent:client:))]
        fn handle_event(&self, event: Option<&NSEvent>, client: Option<&AnyObject>) -> Bool {
            let (Some(event), Some(client)) = (event, client) else {
                return Bool::NO;
            };
            // Modifier-only changes are only used to spot ⌃⇧; the app still gets them.
            if event.r#type() == NSEventType::FlagsChanged {
                let fire = self
                    .ivars()
                    .toggle
                    .borrow_mut()
                    .modifiers_changed(event::modifiers(event).for_toggle(), event.timestamp());
                if fire {
                    self.handle(client, KeyInput::Toggle);
                }
                return Bool::NO;
            }
            // Any other event cancels a pending ⌃⇧: a key (it was ⌃⇧A, ⌃⇧Tab, …) or a click.
            self.ivars().toggle.borrow_mut().cancel();
            let Some(key) = event::key_input(event) else {
                return Bool::NO;
            };
            Bool::new(self.handle(client, key))
        }

        /// Which events IMK sends us: key presses; modifier changes for the ⌃⇧ shortcut; and
        /// mouse clicks, only to cancel a pending ⌃⇧ (⌃⇧-click is not the toggle).
        #[unsafe(method(recognizedEvents:))]
        fn recognized_events(&self, _client: Option<&AnyObject>) -> usize {
            (NSEventMask::KeyDown
                | NSEventMask::FlagsChanged
                | NSEventMask::LeftMouseDown
                | NSEventMask::RightMouseDown
                | NSEventMask::OtherMouseDown)
                .0 as usize
        }

        /// The app discarded the word being typed (e.g. a web page cleared its field): forget it
        /// without inserting anything, so the next letter starts a new word.
        #[unsafe(method(cancelComposition))]
        fn cancel_composition(&self) {
            self.ivars().session.borrow_mut().cancel();
            // SAFETY: `cancelComposition` is declared on `IMKInputController` with no arguments
            // and no result; the superclass's version clears IMK's own composition state.
            let () = unsafe { msg_send![super(self), cancelComposition] };
        }

        /// IMK asks us to finish the word: focus moved, the user clicked, the app changed.
        #[unsafe(method(commitComposition:))]
        fn commit_composition(&self, client: Option<&AnyObject>) {
            self.commit(client);
        }

        /// MinuxKey becomes the active input method for this field. Re-checks the menu-bar icon,
        /// in case a "selected input source changed" notification was missed.
        #[unsafe(method(activateServer:))]
        fn activate_server(&self, client: Option<&AnyObject>) {
            status::update_visibility();
            // SAFETY: `activateServer:` is declared on `IMKInputController` with one optional
            // object argument and no result; we pass IMK's own argument on unchanged.
            let () = unsafe { msg_send![super(self), activateServer: client] };
        }

        /// MinuxKey stops being the active input method for this field (another field, another
        /// app, or another input source): finish the word.
        #[unsafe(method(deactivateServer:))]
        fn deactivate_server(&self, client: Option<&AnyObject>) {
            self.commit(client);
        }
    }
);

impl MinuxKeyController {
    /// Runs one key through the session, applies the result, flips the mode if asked.
    /// Returns whether the key was consumed.
    fn handle(&self, client: &AnyObject, key: KeyInput) -> bool {
        let response = self.ivars().session.borrow_mut().handle(
            key,
            mode::is_enabled(),
            preferences::config(),
        );
        apply(client, &response);
        if response.toggled {
            mode::set_enabled(!mode::is_enabled());
            status::refresh();
        }
        response.consumed
    }

    /// Commits the word in progress, with the end-of-word restore check (FR-005). Focus moved,
    /// so a pending ⌃⇧ is cancelled too.
    fn commit(&self, client: Option<&AnyObject>) {
        self.ivars().toggle.borrow_mut().cancel();
        let response = self.ivars().session.borrow_mut().commit();
        if let Some(client) = client {
            apply(client, &response);
        }
    }
}

/// Applies the session's actions to the client, in order.
fn apply(client: &AnyObject, response: &Response) {
    // "No replacement": the client replaces its current marked text (or inserts at the caret).
    let no_replacement = NSRange::new(NSNotFound as usize, 0);
    for action in &response.actions {
        match action {
            ClientAction::SetMarked(text) => {
                let ns_text = NSString::from_str(text);
                // The caret goes after the last character (`length` is in UTF-16 units).
                let caret = NSRange::new(ns_text.length(), 0);
                // SAFETY: `IMKTextInput` declares `- (void)setMarkedText:(id)string
                // selectionRange:(NSRange)selectionRange replacementRange:(NSRange)replacementRange`;
                // `string` may be an NSString, and both ranges are plain `NSRange` values.
                let () = unsafe {
                    msg_send![client, setMarkedText: &*ns_text, selectionRange: caret, replacementRange: no_replacement]
                };
            }
            ClientAction::Insert(text) => {
                let ns_text = NSString::from_str(text);
                // SAFETY: `IMKTextInput` declares `- (void)insertText:(id)string
                // replacementRange:(NSRange)replacementRange`; `string` may be an NSString.
                let () = unsafe {
                    msg_send![client, insertText: &*ns_text, replacementRange: no_replacement]
                };
            }
        }
    }
}
