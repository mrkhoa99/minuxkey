//! Writing to the document: the underlined word in progress and the committed text (research
//! R6–R7, data-model.md "Session … what the Windows adapter does with each ClientAction").
//!
//! TSF only lets a text service change a document inside an *edit session*: we hand TSF an
//! [`EditSession`] object, and TSF calls its `DoEditSession` when the document is ready, passing a
//! cookie that proves we may edit. From a key handler, TSF can usually run it right away
//! (synchronously); elsewhere it may run a moment later.

use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicU32, Ordering};

use minuxkey_frontend::session::ClientAction;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::TextServices::{
    CLSID_TF_CategoryMgr, GUID_PROP_ATTRIBUTE, ITfCategoryMgr, ITfComposition, ITfCompositionSink,
    ITfContext, ITfContextComposition, ITfEditSession, ITfEditSession_Impl, ITfRange, TF_AE_NONE,
    TF_ANCHOR_END, TF_ANCHOR_START, TF_CONTEXT_EDIT_CONTEXT_FLAGS, TF_DEFAULT_SELECTION,
    TF_E_SYNCHRONOUS, TF_ES_ASYNCDONTCARE, TF_ES_READWRITE, TF_ES_SYNC, TF_SELECTION,
    TF_SELECTIONSTYLE,
};
use windows_core::{BOOL, ComObject, IUnknownImpl, Interface, Result, implement};

use super::tip::{TextService, TextService_Impl};
use super::{ApartmentCell, DllRef, GUID_ATTR_INPUT};

/// Applies `actions` in `context` now if TSF allows it, otherwise as soon as it can.
pub(super) fn run(
    service: &TextService_Impl,
    context: &ITfContext,
    actions: Vec<ClientAction>,
) -> Result<()> {
    let flags = TF_CONTEXT_EDIT_CONTEXT_FLAGS(TF_ES_SYNC.0 | TF_ES_READWRITE.0);
    let session = EditSession::new(service.to_object(), context.clone(), actions.clone());
    let result = request(service, context, session, flags);
    match result {
        // TSF can't run it right now (we are inside another call): queue it instead.
        Err(err) if err.code() == TF_E_SYNCHRONOUS => run_async(service, context, actions),
        other => other,
    }
}

/// Applies `actions` in `context` as soon as TSF allows (used where a synchronous edit is
/// never allowed, such as inside an edit notification).
pub(super) fn run_async(
    service: &TextService_Impl,
    context: &ITfContext,
    actions: Vec<ClientAction>,
) -> Result<()> {
    if actions.is_empty() {
        return Ok(());
    }
    let flags = TF_CONTEXT_EDIT_CONTEXT_FLAGS(TF_ES_ASYNCDONTCARE.0 | TF_ES_READWRITE.0);
    let session = EditSession::new(service.to_object(), context.clone(), actions);
    request(service, context, session, flags)
}

fn request(
    service: &TextService_Impl,
    context: &ITfContext,
    session: EditSession,
    flags: TF_CONTEXT_EDIT_CONTEXT_FLAGS,
) -> Result<()> {
    let client_id = service.state.borrow_mut().client_id;
    let session: ITfEditSession = session.into();
    // SAFETY: plain COM call; TSF keeps a reference to `session` until it has run. The returned
    // HRESULT is the session's own result (for a synchronous request).
    let hr = unsafe { context.RequestEditSession(client_id, &session, flags) }?;
    hr.ok()
}

/// One batch of [`ClientAction`]s to apply when TSF calls back.
#[implement(ITfEditSession, Agile = false)]
struct EditSession {
    _dll: DllRef,
    service: ComObject<TextService>,
    /// In an `ApartmentCell` because COM interface pointers aren't `Send + Sync` in Rust (see
    /// `ApartmentCell` for why that is sound here).
    context: ApartmentCell<ITfContext>,
    actions: Vec<ClientAction>,
}

impl EditSession {
    fn new(
        service: ComObject<TextService>,
        context: ITfContext,
        actions: Vec<ClientAction>,
    ) -> Self {
        EditSession {
            _dll: DllRef::new(),
            service,
            context: ApartmentCell::new(context),
            actions,
        }
    }
}

impl ITfEditSession_Impl for EditSession_Impl {
    fn DoEditSession(&self, cookie: u32) -> Result<()> {
        for action in &self.actions {
            match action {
                ClientAction::SetMarked(text) => self.set_marked(cookie, text)?,
                ClientAction::Insert(text) => self.insert(cookie, text)?,
            }
        }
        Ok(())
    }
}

impl EditSession_Impl {
    /// The composition on screen in our context, if any.
    fn composition(&self) -> Option<ITfComposition> {
        let state = self.service.state.borrow_mut();
        match &state.composition {
            Some((composition, context)) if *context == self.context.get() => {
                Some(composition.clone())
            }
            _ => None,
        }
    }

    /// Shows `text` as the word in progress, underlined (`""` removes it).
    fn set_marked(&self, cookie: u32, text: &str) -> Result<()> {
        let existing = self.composition();
        if text.is_empty() {
            if let Some(composition) = existing {
                // SAFETY: valid interfaces and our edit cookie.
                unsafe {
                    composition.GetRange()?.SetText(cookie, 0, &[])?;
                    composition.EndComposition(cookie)?;
                }
                self.service.state.borrow_mut().composition = None;
            }
            return Ok(());
        }
        let composition = match existing {
            Some(composition) => composition,
            None => self.start_composition(cookie)?,
        };
        let utf16: Vec<u16> = text.encode_utf16().collect();
        // SAFETY: valid interfaces and our edit cookie; `utf16` lives for the call.
        let range = unsafe { composition.GetRange() }?;
        unsafe { range.SetText(cookie, 0, &utf16) }?;
        set_underline(&self.context.get(), cookie, &range)?;
        place_caret_after(&self.context.get(), cookie, &range)
    }

    /// Commits `text`: it replaces the word in progress (or the selection) as normal text.
    fn insert(&self, cookie: u32, text: &str) -> Result<()> {
        let utf16: Vec<u16> = text.encode_utf16().collect();
        let range = match self.composition() {
            // SAFETY: valid interface.
            Some(composition) => unsafe { composition.GetRange() }?,
            None => selection(&self.context.get(), cookie)?,
        };
        // SAFETY: valid interfaces and our edit cookie; `utf16` lives for the call.
        unsafe { range.SetText(cookie, 0, &utf16) }?;
        clear_underline(&self.context.get(), cookie, &range)?;
        place_caret_after(&self.context.get(), cookie, &range)?;
        if let Some(composition) = self.composition() {
            // SAFETY: valid interface and our edit cookie.
            unsafe { composition.EndComposition(cookie) }?;
            self.service.state.borrow_mut().composition = None;
        }
        Ok(())
    }

    /// Starts a composition at the selection and remembers it.
    fn start_composition(&self, cookie: u32) -> Result<ITfComposition> {
        let context = self.context.get();
        let range = selection(&context, cookie)?;
        let contexts: ITfContextComposition = context.cast()?;
        let sink: ITfCompositionSink = self.service.to_interface();
        // SAFETY: valid interfaces and our edit cookie; TSF keeps `sink` while composing.
        let composition = unsafe { contexts.StartComposition(cookie, &range, &sink) }?;
        self.service.state.borrow_mut().composition = Some((composition.clone(), context));
        Ok(composition)
    }
}

/// The current selection (or caret) as a range.
fn selection(context: &ITfContext, cookie: u32) -> Result<ITfRange> {
    let mut selections = [TF_SELECTION::default()];
    let mut fetched = 0u32;
    // SAFETY: `selections` has room for one entry and `fetched` is writable.
    unsafe { context.GetSelection(cookie, TF_DEFAULT_SELECTION, &mut selections, &mut fetched) }?;
    // `TF_SELECTION` holds the range in a `ManuallyDrop` (C structs don't run destructors), so we
    // take it out ourselves: otherwise its reference would leak.
    let [selection] = selections;
    let range = ManuallyDrop::into_inner(selection.range);
    match (fetched, range) {
        (1, Some(range)) => Ok(range),
        _ => Err(windows::Win32::Foundation::E_FAIL.into()),
    }
}

/// Is the selection inside `composition` (its ends included)? Read-only, so it works inside an
/// edit notification.
pub(super) fn selection_inside(
    context: &ITfContext,
    cookie: u32,
    composition: &ITfComposition,
) -> Result<bool> {
    let selected = selection(context, cookie)?;
    // SAFETY: valid interfaces and a read cookie from TSF.
    let word = unsafe { composition.GetRange() }?;
    // `CompareStart`: is our start before (-1), at (0) or after (1) the word's start?
    let start = unsafe { selected.CompareStart(cookie, &word, TF_ANCHOR_START) }?;
    let end = unsafe { selected.CompareEnd(cookie, &word, TF_ANCHOR_END) }?;
    Ok(start >= 0 && end <= 0)
}

/// Puts the caret right after `range`.
fn place_caret_after(context: &ITfContext, cookie: u32, range: &ITfRange) -> Result<()> {
    // SAFETY: valid interfaces and our edit cookie.
    let caret = unsafe { range.Clone() }?;
    unsafe { caret.Collapse(cookie, TF_ANCHOR_END) }?;
    let selection = TF_SELECTION {
        range: ManuallyDrop::new(Some(caret)),
        style: TF_SELECTIONSTYLE {
            ase: TF_AE_NONE,
            fInterimChar: BOOL::from(false),
        },
    };
    // SAFETY: `selection` is valid for the call.
    let result = unsafe { context.SetSelection(cookie, std::slice::from_ref(&selection)) };
    // Release our reference to `caret` (see `selection` about `ManuallyDrop`).
    drop(ManuallyDrop::into_inner(selection.range));
    result
}

/// The GUID atom of our "word in progress" display attribute, registered once per process.
static ATTR_ATOM: AtomicU32 = AtomicU32::new(0);

fn attribute_atom() -> Result<u32> {
    let atom = ATTR_ATOM.load(Ordering::Relaxed);
    if atom != 0 {
        return Ok(atom);
    }
    // SAFETY: creating a system COM object by its documented class ID; registering a GUID.
    let categories: ITfCategoryMgr =
        unsafe { CoCreateInstance(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER) }?;
    let atom = unsafe { categories.RegisterGUID(&GUID_ATTR_INPUT) }?;
    ATTR_ATOM.store(atom, Ordering::Relaxed);
    Ok(atom)
}

/// Marks `range` with our display attribute: apps draw it underlined (research R7).
fn set_underline(context: &ITfContext, cookie: u32, range: &ITfRange) -> Result<()> {
    let atom = attribute_atom()?;
    // The property stores the atom as a 32-bit integer; `as i32` keeps its bits.
    let value = VARIANT::from(atom as i32);
    // SAFETY: valid interfaces, our edit cookie, and `value` valid for the call.
    unsafe {
        let property = context.GetProperty(&GUID_PROP_ATTRIBUTE)?;
        property.SetValue(cookie, range, &value)
    }
}

/// Removes our display attribute from `range` (committed text is normal text).
fn clear_underline(context: &ITfContext, cookie: u32, range: &ITfRange) -> Result<()> {
    // SAFETY: valid interfaces and our edit cookie.
    unsafe {
        let property = context.GetProperty(&GUID_PROP_ATTRIBUTE)?;
        property.Clear(cookie, range)
    }
}
