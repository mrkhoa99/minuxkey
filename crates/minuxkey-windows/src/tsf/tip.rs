//! MinuxKey's text input processor (TIP): the object TSF activates in each app (research R6,
//! contracts/tip.md "Behavior").
//!
//! TSF creates one `TextService` per UI thread that uses MinuxKey and calls it through several
//! interfaces, each in its own file:
//! - here: activation, focus changes (`ITfThreadMgrEventSink`), edits and selection moves
//!   (`ITfTextEditSink`), and the app ending a composition (`ITfCompositionSink`);
//! - `keys.rs`: key presses (`ITfKeyEventSink`);
//! - `display_attr.rs`: what an underlined word looks like (`ITfDisplayAttributeProvider`).
//!
//! All of them share one [`State`], kept in an [`ApartmentCell`].

use minuxkey_core::Config;
use minuxkey_frontend::session::{ClientAction, Session};
use minuxkey_frontend::toggle::ToggleDetector;
use windows::Win32::UI::TextServices::{
    IEnumTfDisplayAttributeInfo, ITfCompartmentEventSink, ITfComposition, ITfCompositionSink,
    ITfCompositionSink_Impl, ITfContext, ITfDisplayAttributeInfo, ITfDisplayAttributeProvider,
    ITfDisplayAttributeProvider_Impl, ITfDocumentMgr, ITfEditRecord, ITfKeyEventSink,
    ITfKeystrokeMgr, ITfSource, ITfTextEditSink, ITfTextEditSink_Impl, ITfTextInputProcessor,
    ITfTextInputProcessor_Impl, ITfTextInputProcessorEx, ITfTextInputProcessorEx_Impl,
    ITfThreadMgr, ITfThreadMgrEventSink, ITfThreadMgrEventSink_Impl, TF_INVALID_COOKIE,
};
use windows_core::{GUID, IUnknownImpl, Interface, Ref, Result, implement};

use super::compartments::Compartments;
use super::indicator::Indicator;
use super::{ApartmentCell, DllRef, composition, display_attr};

/// Everything a `TextService` remembers between calls.
pub(super) struct State {
    /// The thread manager TSF gave us in `ActivateEx`, until `Deactivate`.
    pub(super) thread_mgr: Option<ITfThreadMgr>,
    /// Our client ID for this thread: TSF wants it on every edit session.
    pub(super) client_id: u32,
    /// Cookie of our `ITfThreadMgrEventSink` registration.
    thread_mgr_sink: u32,
    /// The context we watch for edits (`ITfTextEditSink`) and its cookie.
    text_edit_sink: Option<(ITfSource, u32)>,
    /// The word in progress and the engine (shared with macOS, `minuxkey-frontend`).
    pub(super) session: Session,
    /// The composition (underlined word) on screen, if any, and the context it is in.
    pub(super) composition: Option<(ITfComposition, ITfContext)>,
    /// Recognizes Ctrl+Shift pressed and released alone.
    pub(super) toggle: ToggleDetector,
    /// Vietnamese on (`true`) or off.
    pub(super) enabled: bool,
    /// The input method and tone style the next word uses.
    pub(super) config: Config,
    /// The VI/EN item in the taskbar's input indicator (US2).
    pub(super) indicator: Option<Indicator>,
    /// The shared settings (US2, US3).
    pub(super) compartments: Option<Compartments>,
}

impl State {
    fn new() -> Self {
        State {
            thread_mgr: None,
            client_id: 0,
            thread_mgr_sink: TF_INVALID_COOKIE,
            text_edit_sink: None,
            session: Session::new(),
            composition: None,
            toggle: ToggleDetector::default(),
            enabled: true,
            config: Config::default(),
            indicator: None,
            compartments: None,
        }
    }
}

/// The text input processor. One per UI thread that uses MinuxKey.
// `Agile = false`: TSF calls us on our UI thread only (see `ApartmentCell`).
#[implement(
    ITfTextInputProcessorEx,
    ITfTextInputProcessor,
    ITfThreadMgrEventSink,
    ITfTextEditSink,
    ITfCompositionSink,
    ITfKeyEventSink,
    ITfDisplayAttributeProvider,
    ITfCompartmentEventSink,
    Agile = false
)]
pub(super) struct TextService {
    _dll: DllRef,
    pub(super) state: ApartmentCell<State>,
}

impl TextService {
    pub(super) fn new() -> Self {
        TextService {
            _dll: DllRef::new(),
            state: ApartmentCell::new(State::new()),
        }
    }
}

impl TextService_Impl {
    /// Applies a session response in `context`: shows or commits text through an edit session.
    pub(super) fn apply(&self, context: &ITfContext, actions: Vec<ClientAction>) -> Result<()> {
        if actions.is_empty() {
            return Ok(());
        }
        composition::run(self, context, actions)
    }

    /// Ends the word in progress (focus moved, the user clicked elsewhere, Vietnamese switched
    /// off): `Session::commit` decides the final text (with the restore check), then it is
    /// written into the context that holds the composition.
    pub(super) fn commit(&self) -> Result<()> {
        let (actions, context) = {
            let mut state = self.state.borrow_mut();
            let actions = state.session.commit().actions;
            let context = state
                .composition
                .as_ref()
                .map(|(_, context)| context.clone());
            (actions, context)
        };
        match context {
            Some(context) => self.apply(&context, actions),
            // No composition on screen: nothing to write; the session is already reset.
            None => Ok(()),
        }
    }

    /// Starts watching `document`'s top context for edits and selection moves, instead of
    /// whatever we watched before.
    fn watch_document(&self, document: Option<&ITfDocumentMgr>) -> Result<()> {
        let old = self.state.borrow_mut().text_edit_sink.take();
        if let Some((source, cookie)) = old {
            // SAFETY: unregistering a sink we registered on this source.
            unsafe { source.UnadviseSink(cookie) }?;
        }
        let Some(document) = document else {
            return Ok(());
        };
        // SAFETY: plain COM calls on valid interfaces.
        let context = match unsafe { document.GetTop() } {
            Ok(context) => context,
            // An empty document (no context yet) is normal: nothing to watch.
            Err(_) => return Ok(()),
        };
        let source: ITfSource = context.cast()?;
        let sink: ITfTextEditSink = self.to_interface();
        // SAFETY: registering our own sink; TSF keeps a reference until `UnadviseSink`.
        let cookie = unsafe { source.AdviseSink(&ITfTextEditSink::IID, &sink) }?;
        self.state.borrow_mut().text_edit_sink = Some((source, cookie));
        Ok(())
    }
}

impl ITfTextInputProcessor_Impl for TextService_Impl {
    fn Activate(&self, thread_mgr: Ref<ITfThreadMgr>, client_id: u32) -> Result<()> {
        self.ActivateEx(thread_mgr, client_id, 0)
    }

    fn Deactivate(&self) -> Result<()> {
        // Finish the word first, while we can still edit the document.
        let _ = self.commit();
        let _ = self.watch_document(None);
        let (thread_mgr, client_id, cookie, indicator, compartments) = {
            let mut state = self.state.borrow_mut();
            let cookie = std::mem::replace(&mut state.thread_mgr_sink, TF_INVALID_COOKIE);
            (
                state.thread_mgr.take(),
                state.client_id,
                cookie,
                state.indicator.take(),
                state.compartments.take(),
            )
        };
        if let Some(compartments) = compartments {
            compartments.unadvise();
        }
        let Some(thread_mgr) = thread_mgr else {
            return Ok(());
        };
        if let Some(indicator) = indicator {
            indicator.remove(&thread_mgr);
        }
        if let Ok(keystrokes) = thread_mgr.cast::<ITfKeystrokeMgr>() {
            // SAFETY: unregistering the key sink we registered for `client_id`.
            let _ = unsafe { keystrokes.UnadviseKeyEventSink(client_id) };
        }
        if cookie != TF_INVALID_COOKIE {
            if let Ok(source) = thread_mgr.cast::<ITfSource>() {
                // SAFETY: unregistering the sink we registered with this cookie.
                let _ = unsafe { source.UnadviseSink(cookie) };
            }
        }
        *self.state.borrow_mut() = State::new();
        Ok(())
    }
}

impl ITfTextInputProcessorEx_Impl for TextService_Impl {
    fn ActivateEx(&self, thread_mgr: Ref<ITfThreadMgr>, client_id: u32, _flags: u32) -> Result<()> {
        let thread_mgr = thread_mgr.ok()?.clone();
        {
            let mut state = self.state.borrow_mut();
            state.thread_mgr = Some(thread_mgr.clone());
            state.client_id = client_id;
        }
        let result = self.activate_sinks(&thread_mgr, client_id);
        if result.is_err() {
            // Half-activated is worse than not at all: undo what worked.
            let _ = self.Deactivate();
        }
        result
    }
}

impl TextService_Impl {
    fn activate_sinks(&self, thread_mgr: &ITfThreadMgr, client_id: u32) -> Result<()> {
        // Focus changes between documents (fields, windows).
        let source: ITfSource = thread_mgr.cast()?;
        let sink: ITfThreadMgrEventSink = self.to_interface();
        // SAFETY: registering our own sink; unregistered in `Deactivate`.
        let cookie = unsafe { source.AdviseSink(&ITfThreadMgrEventSink::IID, &sink) }?;
        self.state.borrow_mut().thread_mgr_sink = cookie;

        // Key presses.
        let keystrokes: ITfKeystrokeMgr = thread_mgr.cast()?;
        let key_sink: ITfKeyEventSink = self.to_interface();
        // SAFETY: registering our own sink; unregistered in `Deactivate`.
        unsafe { keystrokes.AdviseKeyEventSink(client_id, &key_sink, true) }?;

        // The document that has focus now.
        // SAFETY: plain COM call; an error just means no document has focus yet.
        if let Ok(document) = unsafe { thread_mgr.GetFocus() } {
            self.watch_document(Some(&document))?;
        }

        // Settings shared by every app, and the VI/EN item (US2, US3). Neither stops typing if
        // it fails: MinuxKey then just uses the defaults.
        let compartments = Compartments::advise(self, thread_mgr, client_id).ok();
        if let Some(compartments) = &compartments {
            let settings = compartments.load();
            let mut state = self.state.borrow_mut();
            state.enabled = settings.enabled;
            state.config = settings.config;
        }
        let enabled = self.state.borrow_mut().enabled;
        let indicator = Indicator::add(self, thread_mgr, enabled).ok();
        let mut state = self.state.borrow_mut();
        state.compartments = compartments;
        state.indicator = indicator;
        Ok(())
    }
}

impl ITfThreadMgrEventSink_Impl for TextService_Impl {
    fn OnInitDocumentMgr(&self, _document: Ref<ITfDocumentMgr>) -> Result<()> {
        Ok(())
    }

    fn OnUninitDocumentMgr(&self, _document: Ref<ITfDocumentMgr>) -> Result<()> {
        Ok(())
    }

    /// Another field or window got focus: the word in progress ends (FR-005).
    fn OnSetFocus(&self, focus: Ref<ITfDocumentMgr>, _previous: Ref<ITfDocumentMgr>) -> Result<()> {
        let _ = self.commit();
        self.state.borrow_mut().toggle.cancel();
        self.watch_document(focus.as_ref())
    }

    fn OnPushContext(&self, _context: Ref<ITfContext>) -> Result<()> {
        Ok(())
    }

    fn OnPopContext(&self, _context: Ref<ITfContext>) -> Result<()> {
        Ok(())
    }
}

impl ITfTextEditSink_Impl for TextService_Impl {
    /// Something edited the document. If the selection moved out of the word in progress (the
    /// user clicked elsewhere), the word ends (FR-005).
    fn OnEndEdit(
        &self,
        context: Ref<ITfContext>,
        read_cookie: u32,
        record: Ref<ITfEditRecord>,
    ) -> Result<()> {
        let (Some(context), Some(record)) = (context.as_ref(), record.as_ref()) else {
            return Ok(());
        };
        // SAFETY: plain COM call on a valid interface.
        let selection_moved = unsafe { record.GetSelectionStatus() }?.as_bool();
        if !selection_moved {
            return Ok(());
        }
        let composition = self.state.borrow_mut().composition.clone();
        let Some((composition, _)) = composition else {
            return Ok(());
        };
        if !composition::selection_inside(context, read_cookie, &composition)? {
            // We are inside TSF's edit notification: we can't edit here, so ask for an
            // asynchronous edit session that commits as soon as TSF allows.
            let actions = self.state.borrow_mut().session.commit().actions;
            composition::run_async(self, context, actions)?;
        }
        Ok(())
    }
}

impl ITfCompositionSink_Impl for TextService_Impl {
    /// The app ended our composition itself (it already kept the text): forget the word.
    fn OnCompositionTerminated(
        &self,
        _write_cookie: u32,
        _composition: Ref<ITfComposition>,
    ) -> Result<()> {
        let mut state = self.state.borrow_mut();
        state.composition = None;
        state.session.cancel();
        Ok(())
    }
}

impl ITfDisplayAttributeProvider_Impl for TextService_Impl {
    fn EnumDisplayAttributeInfo(&self) -> Result<IEnumTfDisplayAttributeInfo> {
        Ok(display_attr::Enumerator::new().into())
    }

    fn GetDisplayAttributeInfo(&self, guid: *const GUID) -> Result<ITfDisplayAttributeInfo> {
        display_attr::info_for(guid)
    }
}
