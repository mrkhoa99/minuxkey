//! What a word in progress looks like: underlined, in the app's own colors (research R7).
//!
//! TSF asks the text service (through `ITfDisplayAttributeProvider`, implemented in `tip.rs`)
//! for the attribute behind the GUID we put on the composition range. We have exactly one.

use std::sync::atomic::{AtomicUsize, Ordering};

use windows::Win32::Foundation::{E_INVALIDARG, E_POINTER, S_FALSE};
use windows::Win32::UI::TextServices::{
    IEnumTfDisplayAttributeInfo, IEnumTfDisplayAttributeInfo_Impl, ITfDisplayAttributeInfo,
    ITfDisplayAttributeInfo_Impl, TF_ATTR_INPUT, TF_CT_NONE, TF_DA_COLOR, TF_DISPLAYATTRIBUTE,
    TF_LS_SOLID,
};
use windows_core::{BOOL, BSTR, GUID, Result, implement};

use super::{DllRef, GUID_ATTR_INPUT};

/// The attribute: a solid underline, the app's text and background colors.
fn attribute() -> TF_DISPLAYATTRIBUTE {
    let default_color = TF_DA_COLOR {
        r#type: TF_CT_NONE,
        ..Default::default()
    };
    TF_DISPLAYATTRIBUTE {
        crText: default_color,
        crBk: default_color,
        lsStyle: TF_LS_SOLID,
        fBoldLine: BOOL::from(false),
        crLine: default_color,
        bAttr: TF_ATTR_INPUT,
    }
}

/// TSF asks for the attribute behind `guid`.
pub(super) fn info_for(guid: *const GUID) -> Result<ITfDisplayAttributeInfo> {
    if guid.is_null() {
        return Err(E_POINTER.into());
    }
    // SAFETY: checked non-null; TSF passes a valid GUID pointer.
    if unsafe { *guid } == GUID_ATTR_INPUT {
        Ok(Info {
            _dll: DllRef::new(),
        }
        .into())
    } else {
        Err(E_INVALIDARG.into())
    }
}

/// Our one display attribute.
#[implement(ITfDisplayAttributeInfo, Agile = false)]
struct Info {
    _dll: DllRef,
}

impl ITfDisplayAttributeInfo_Impl for Info_Impl {
    fn GetGUID(&self) -> Result<GUID> {
        Ok(GUID_ATTR_INPUT)
    }

    fn GetDescription(&self) -> Result<BSTR> {
        Ok(BSTR::from("MinuxKey: word being typed"))
    }

    fn GetAttributeInfo(&self, out: *mut TF_DISPLAYATTRIBUTE) -> Result<()> {
        if out.is_null() {
            return Err(E_POINTER.into());
        }
        // SAFETY: checked non-null; TSF passes writable storage for one attribute.
        unsafe { *out = attribute() };
        Ok(())
    }

    fn SetAttributeInfo(&self, _attribute: *const TF_DISPLAYATTRIBUTE) -> Result<()> {
        // The attribute is fixed (no user customization).
        Ok(())
    }

    fn Reset(&self) -> Result<()> {
        Ok(())
    }
}

/// Lists our display attributes for TSF (there is one).
#[implement(IEnumTfDisplayAttributeInfo, Agile = false)]
pub(super) struct Enumerator {
    _dll: DllRef,
    /// How many items have been handed out (0 or 1).
    position: AtomicUsize,
}

impl Enumerator {
    pub(super) fn new() -> Self {
        Enumerator {
            _dll: DllRef::new(),
            position: AtomicUsize::new(0),
        }
    }
}

impl IEnumTfDisplayAttributeInfo_Impl for Enumerator_Impl {
    fn Clone(&self) -> Result<IEnumTfDisplayAttributeInfo> {
        let copy = Enumerator::new();
        copy.position
            .store(self.position.load(Ordering::SeqCst), Ordering::SeqCst);
        Ok(copy.into())
    }

    fn Next(
        &self,
        count: u32,
        out: *mut Option<ITfDisplayAttributeInfo>,
        fetched: *mut u32,
    ) -> Result<()> {
        if out.is_null() {
            return Err(E_POINTER.into());
        }
        let mut given = 0u32;
        if count > 0 && self.position.load(Ordering::SeqCst) == 0 {
            // SAFETY: checked non-null; TSF passes room for `count` (≥ 1) items.
            unsafe { out.write(Some(info_for(&GUID_ATTR_INPUT)?)) };
            self.position.store(1, Ordering::SeqCst);
            given = 1;
        }
        if !fetched.is_null() {
            // SAFETY: checked non-null; optional out-parameter from TSF.
            unsafe { *fetched = given };
        }
        if given == count {
            Ok(())
        } else {
            // Fewer than asked for: S_FALSE is a success code, so return it as an error value
            // only to carry it; TSF treats it as "end of list".
            Err(S_FALSE.into())
        }
    }

    fn Reset(&self) -> Result<()> {
        self.position.store(0, Ordering::SeqCst);
        Ok(())
    }

    fn Skip(&self, count: u32) -> Result<()> {
        if count > 0 {
            self.position.store(1, Ordering::SeqCst);
        }
        Ok(())
    }
}
