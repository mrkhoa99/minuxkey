//! The VI/EN item in the taskbar's input indicator, and its menu (research R9, contracts/tip.md
//! "Input indicator item").
//!
//! Windows 8 and later show a text service's *input mode* item (`GUID_LBI_INPUTMODE`) as an icon
//! next to the keyboard indicator. A left click switches Vietnamese on or off; a right click opens
//! MinuxKey's menu: on/off, Telex/VNI, tone style, the engine options (020: restore, mark
//! placement, split-vowel tone target), and the version. (Older-style language bars ask
//! through `InitMenu`/`OnMenuSelect` instead; both paths share [`MENU`].)

use std::sync::atomic::{AtomicBool, Ordering};

use minuxkey_core::{InputMethod, MarkPlacement, SplitToneTarget, ToneStyle};
use minuxkey_frontend::settings::Settings;
use windows::Win32::Foundation::{E_INVALIDARG, E_POINTER, HINSTANCE, POINT, RECT};
use windows::Win32::Graphics::Gdi::HBITMAP;
use windows::Win32::UI::Input::KeyboardAndMouse::GetFocus;
use windows::Win32::UI::TextServices::{
    GUID_LBI_INPUTMODE, ITfLangBarItem, ITfLangBarItem_Impl, ITfLangBarItemButton,
    ITfLangBarItemButton_Impl, ITfLangBarItemMgr, ITfLangBarItemSink, ITfMenu, ITfSource,
    ITfSource_Impl, ITfThreadMgr, TF_LANGBARITEMINFO, TF_LBI_CLK_LEFT, TF_LBI_CLK_RIGHT,
    TF_LBI_ICON, TF_LBI_STYLE_BTN_BUTTON, TF_LBI_STYLE_SHOWNINTRAY, TF_LBI_TOOLTIP,
    TF_LBMENUF_CHECKED, TF_LBMENUF_GRAYED, TF_LBMENUF_RADIOCHECKED, TF_LBMENUF_SEPARATOR,
    TfLBIClick,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetSystemMetrics, HICON, IMAGE_ICON,
    LR_DEFAULTCOLOR, LoadImageW, MB_ICONINFORMATION, MB_OK, MENU_ITEM_FLAGS, MF_CHECKED, MF_GRAYED,
    MF_SEPARATOR, MF_STRING, MessageBoxW, SM_CXSMICON, TPM_BOTTOMALIGN, TPM_LEFTALIGN,
    TPM_NONOTIFY, TPM_RETURNCMD, TrackPopupMenuEx,
};
use windows_core::{
    BOOL, BSTR, ComObject, GUID, HSTRING, IUnknown, IUnknownImpl, Interface, PCWSTR, Ref, Result,
    implement,
};

use super::tip::{TextService, TextService_Impl};
use super::{ApartmentCell, CLSID_MINUXKEY, DllRef, IDI_EN, IDI_VI, module};

/// Menu command IDs.
const CMD_TOGGLE: u32 = 1;
const CMD_TELEX: u32 = 2;
const CMD_VNI: u32 = 3;
const CMD_TONE_NEW: u32 = 4;
const CMD_TONE_OLD: u32 = 5;
const CMD_ABOUT: u32 = 6;
// Feature 020 (specs/020-engine-options-windows-linux/contracts/menus.md).
const CMD_RESTORE: u32 = 7;
const CMD_MARKS_FREE: u32 = 8;
const CMD_MARKS_STRICT: u32 = 9;
const CMD_SPLIT_FIRST: u32 = 10;
const CMD_SPLIT_LAST: u32 = 11;
const CMD_SPLIT_PLAIN: u32 = 12;
/// A grayed line under the split-vowel choices; choosing it does nothing.
const CMD_SPLIT_HINT: u32 = 13;
/// A separator line in [`MENU`].
const SEPARATOR: u32 = 0;

/// The menu, top to bottom (012 contracts/tip.md, 020 contracts/menus.md).
const MENU: [u32; 19] = [
    CMD_TOGGLE,
    SEPARATOR,
    CMD_TELEX,
    CMD_VNI,
    SEPARATOR,
    CMD_TONE_NEW,
    CMD_TONE_OLD,
    SEPARATOR,
    CMD_RESTORE,
    SEPARATOR,
    CMD_MARKS_FREE,
    CMD_MARKS_STRICT,
    SEPARATOR,
    CMD_SPLIT_FIRST,
    CMD_SPLIT_LAST,
    CMD_SPLIT_PLAIN,
    CMD_SPLIT_HINT,
    SEPARATOR,
    CMD_ABOUT,
];

/// How a menu entry is marked.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    /// No mark.
    None,
    /// The chosen item of a group (a dot in the language bar's menu).
    Radio,
    /// An on/off item that is on (a check mark), 020's restore switch.
    Check,
}

/// How one menu entry looks right now.
struct Entry {
    label: String,
    mark: Mark,
    grayed: bool,
}

fn entry(command: u32, enabled: bool, settings: Settings) -> Entry {
    let plain = |label: &str| Entry {
        label: label.to_owned(),
        mark: Mark::None,
        grayed: false,
    };
    let radio = |label: &str, checked: bool| Entry {
        label: label.to_owned(),
        mark: if checked { Mark::Radio } else { Mark::None },
        grayed: false,
    };
    match command {
        CMD_TOGGLE if enabled => plain("Turn Vietnamese Off"),
        CMD_TOGGLE => plain("Turn Vietnamese On"),
        CMD_TELEX => radio("Telex", settings.method == InputMethod::Telex),
        CMD_VNI => radio("VNI", settings.method == InputMethod::Vni),
        CMD_TONE_NEW => radio(
            "Tone style: new (hoà)",
            settings.tone_style == ToneStyle::New,
        ),
        CMD_TONE_OLD => radio(
            "Tone style: old (hòa)",
            settings.tone_style == ToneStyle::Old,
        ),
        CMD_RESTORE => Entry {
            label: "Restore English words (text stays text)".to_owned(),
            mark: if settings.restore {
                Mark::Check
            } else {
                Mark::None
            },
            grayed: false,
        },
        CMD_MARKS_FREE => radio(
            "Marks: free (dduongw → đương)",
            settings.placement == MarkPlacement::Free,
        ),
        CMD_MARKS_STRICT => radio(
            "Marks: strict (only right after a letter)",
            settings.placement == MarkPlacement::Strict,
        ),
        CMD_SPLIT_FIRST => radio(
            "Split vowels: tone on first group (minus → mínu)",
            settings.split_tone == SplitToneTarget::FirstGroup,
        ),
        CMD_SPLIT_LAST => radio(
            "Split vowels: tone on last group (minus → minú)",
            settings.split_tone == SplitToneTarget::LastGroup,
        ),
        CMD_SPLIT_PLAIN => radio(
            "Split vowels: tone key as a letter (minus → minus)",
            settings.split_tone == SplitToneTarget::PlainLetter,
        ),
        CMD_SPLIT_HINT => Entry {
            label: "Split vowels apply only when restore is off".to_owned(),
            mark: Mark::None,
            grayed: true,
        },
        _ => plain("About MinuxKey…"),
    }
}

/// MinuxKey's VI/EN item, as kept in the text service's state.
#[derive(Clone)]
pub(super) struct Indicator {
    item: ComObject<IndicatorItem>,
}

impl Indicator {
    /// Creates the item and adds it to the input indicator.
    pub(super) fn add(
        service: &TextService_Impl,
        thread_mgr: &ITfThreadMgr,
        enabled: bool,
    ) -> Result<Indicator> {
        let item = ComObject::new(IndicatorItem {
            _dll: DllRef::new(),
            service: ApartmentCell::new(Some(service.to_object())),
            sink: ApartmentCell::new(None),
            enabled: AtomicBool::new(enabled),
        });
        let manager: ITfLangBarItemMgr = thread_mgr.cast()?;
        let button: ITfLangBarItemButton = item.to_interface();
        // SAFETY: plain COM call; the manager keeps a reference until `RemoveItem`.
        unsafe { manager.AddItem(&button) }?;
        Ok(Indicator { item })
    }

    /// Removes the item (on deactivation) and breaks its link back to the text service, so the
    /// two objects don't keep each other alive.
    pub(super) fn remove(&self, thread_mgr: &ITfThreadMgr) {
        if let Ok(manager) = thread_mgr.cast::<ITfLangBarItemMgr>() {
            let button: ITfLangBarItemButton = self.item.to_interface();
            // SAFETY: plain COM call removing the item we added.
            let _ = unsafe { manager.RemoveItem(&button) };
        }
        *self.item.service.borrow_mut() = None;
        *self.item.sink.borrow_mut() = None;
    }

    /// Shows VI (`true`) or EN.
    pub(super) fn show(&self, enabled: bool) {
        self.item.enabled.store(enabled, Ordering::SeqCst);
        let sink = self.item.sink.borrow_mut().clone();
        if let Some(sink) = sink {
            // SAFETY: plain COM call telling the indicator to fetch the new icon and tooltip.
            let _ = unsafe { sink.OnUpdate(TF_LBI_ICON | TF_LBI_TOOLTIP) };
        }
    }
}

/// The COM object TSF talks to.
#[implement(ITfLangBarItemButton, ITfLangBarItem, ITfSource, Agile = false)]
struct IndicatorItem {
    _dll: DllRef,
    /// The text service this item belongs to, until it is removed.
    service: ApartmentCell<Option<ComObject<TextService>>>,
    /// Where to report changes (`OnUpdate`), once TSF has registered it.
    sink: ApartmentCell<Option<ITfLangBarItemSink>>,
    enabled: AtomicBool,
}

impl IndicatorItem_Impl {
    fn service(&self) -> Option<ComObject<TextService>> {
        self.service.borrow_mut().clone()
    }

    fn settings(&self) -> Settings {
        self.service()
            .map(|service| service.current_settings())
            .unwrap_or_default()
    }

    /// Runs a menu command.
    fn run(&self, command: u32) -> Result<()> {
        let Some(service) = self.service() else {
            return Ok(());
        };
        let mut settings = service.current_settings();
        match command {
            CMD_TOGGLE => return service.toggle(None),
            CMD_TELEX => settings.method = InputMethod::Telex,
            CMD_VNI => settings.method = InputMethod::Vni,
            CMD_TONE_NEW => settings.tone_style = ToneStyle::New,
            CMD_TONE_OLD => settings.tone_style = ToneStyle::Old,
            CMD_RESTORE => settings.restore = !settings.restore,
            CMD_MARKS_FREE => settings.placement = MarkPlacement::Free,
            CMD_MARKS_STRICT => settings.placement = MarkPlacement::Strict,
            CMD_SPLIT_FIRST => settings.split_tone = SplitToneTarget::FirstGroup,
            CMD_SPLIT_LAST => settings.split_tone = SplitToneTarget::LastGroup,
            CMD_SPLIT_PLAIN => settings.split_tone = SplitToneTarget::PlainLetter,
            CMD_ABOUT => {
                show_about();
                return Ok(());
            }
            _ => return Ok(()),
        }
        service.set_settings(settings);
        Ok(())
    }

    /// Shows the menu at `point` as a pop-up (Windows 8+ input indicator, right click).
    fn popup_menu(&self, point: POINT) -> Result<()> {
        let enabled = self.enabled.load(Ordering::SeqCst);
        let settings = self.settings();
        // SAFETY: creating a menu we destroy below.
        let menu = unsafe { CreatePopupMenu() }?;
        for command in MENU {
            if command == SEPARATOR {
                // SAFETY: valid menu handle.
                unsafe { AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null()) }?;
                continue;
            }
            let entry = entry(command, enabled, settings);
            let mut flags = MF_STRING;
            // A pop-up menu shows a check mark for both kinds.
            if entry.mark != Mark::None {
                flags = MENU_ITEM_FLAGS(flags.0 | MF_CHECKED.0);
            }
            if entry.grayed {
                flags = MENU_ITEM_FLAGS(flags.0 | MF_GRAYED.0);
            }
            let label = HSTRING::from(entry.label);
            // SAFETY: valid menu handle and a zero-terminated label alive for the call.
            unsafe { AppendMenuW(menu, flags, command as usize, &label) }?;
        }
        // SAFETY: valid menu; `TPM_RETURNCMD` returns the chosen ID (0 = none) instead of
        // posting a message. The menu needs a window of this thread: the focused one.
        let chosen = unsafe {
            TrackPopupMenuEx(
                menu,
                (TPM_RETURNCMD | TPM_NONOTIFY | TPM_LEFTALIGN | TPM_BOTTOMALIGN).0,
                point.x,
                point.y,
                GetFocus(),
                None,
            )
        };
        // SAFETY: destroying the menu we created.
        unsafe { DestroyMenu(menu) }?;
        match u32::try_from(chosen.0) {
            Ok(command) if command != 0 => self.run(command),
            _ => Ok(()),
        }
    }
}

impl ITfLangBarItem_Impl for IndicatorItem_Impl {
    fn GetInfo(&self, info: *mut TF_LANGBARITEMINFO) -> Result<()> {
        if info.is_null() {
            return Err(E_POINTER.into());
        }
        let mut description = [0u16; 32];
        for (slot, unit) in description.iter_mut().zip("MinuxKey".encode_utf16()) {
            *slot = unit;
        }
        // SAFETY: checked non-null; TSF passes writable storage for one item description.
        unsafe {
            *info = TF_LANGBARITEMINFO {
                clsidService: CLSID_MINUXKEY,
                guidItem: GUID_LBI_INPUTMODE,
                dwStyle: TF_LBI_STYLE_BTN_BUTTON | TF_LBI_STYLE_SHOWNINTRAY,
                ulSort: 0,
                szDescription: description,
            }
        };
        Ok(())
    }

    fn GetStatus(&self) -> Result<u32> {
        Ok(0)
    }

    fn Show(&self, _show: BOOL) -> Result<()> {
        Ok(())
    }

    fn GetTooltipString(&self) -> Result<BSTR> {
        let tooltip = if self.enabled.load(Ordering::SeqCst) {
            match self.settings().method {
                InputMethod::Telex => "MinuxKey: Vietnamese (Telex)",
                InputMethod::Vni => "MinuxKey: Vietnamese (VNI)",
            }
        } else {
            "MinuxKey: English"
        };
        Ok(BSTR::from(tooltip))
    }
}

impl ITfLangBarItemButton_Impl for IndicatorItem_Impl {
    fn OnClick(&self, click: TfLBIClick, point: &POINT, _area: *const RECT) -> Result<()> {
        if click == TF_LBI_CLK_LEFT {
            return self.run(CMD_TOGGLE);
        }
        if click == TF_LBI_CLK_RIGHT {
            return self.popup_menu(*point);
        }
        Ok(())
    }

    fn InitMenu(&self, menu: Ref<ITfMenu>) -> Result<()> {
        let menu = menu.ok()?;
        let enabled = self.enabled.load(Ordering::SeqCst);
        let settings = self.settings();
        for command in MENU {
            if command == SEPARATOR {
                // SAFETY: valid interface; an empty label for a separator.
                unsafe {
                    menu.AddMenuItem(
                        0,
                        TF_LBMENUF_SEPARATOR,
                        HBITMAP::default(),
                        HBITMAP::default(),
                        &[],
                        std::ptr::null_mut(),
                    )
                }?;
                continue;
            }
            let entry = entry(command, enabled, settings);
            let mut flags = match entry.mark {
                Mark::None => 0,
                Mark::Radio => TF_LBMENUF_RADIOCHECKED,
                Mark::Check => TF_LBMENUF_CHECKED,
            };
            if entry.grayed {
                flags |= TF_LBMENUF_GRAYED;
            }
            let label: Vec<u16> = entry.label.encode_utf16().collect();
            // SAFETY: valid interface; `label` lives for the call; no sub-menu wanted.
            unsafe {
                menu.AddMenuItem(
                    command,
                    flags,
                    HBITMAP::default(),
                    HBITMAP::default(),
                    &label,
                    std::ptr::null_mut(),
                )
            }?;
        }
        Ok(())
    }

    fn OnMenuSelect(&self, command: u32) -> Result<()> {
        self.run(command)
    }

    fn GetIcon(&self) -> Result<HICON> {
        let id = if self.enabled.load(Ordering::SeqCst) {
            IDI_VI
        } else {
            IDI_EN
        };
        // SAFETY: plain query.
        let size = unsafe { GetSystemMetrics(SM_CXSMICON) };
        // `MAKEINTRESOURCE`: a resource is named by its number, passed in the pointer itself.
        let name = PCWSTR(usize::from(id) as *const u16);
        // SAFETY: our own module and an icon resource compiled into it. TSF destroys the icon.
        let handle = unsafe {
            LoadImageW(
                Some(HINSTANCE(module().0)),
                name,
                IMAGE_ICON,
                size,
                size,
                LR_DEFAULTCOLOR,
            )
        }?;
        Ok(HICON(handle.0))
    }

    fn GetText(&self) -> Result<BSTR> {
        Ok(BSTR::from("MinuxKey"))
    }
}

impl ITfSource_Impl for IndicatorItem_Impl {
    fn AdviseSink(&self, iid: *const GUID, sink: Ref<IUnknown>) -> Result<u32> {
        if iid.is_null() {
            return Err(E_POINTER.into());
        }
        // SAFETY: checked non-null; TSF passes a valid IID.
        if unsafe { *iid } != ITfLangBarItemSink::IID {
            return Err(E_INVALIDARG.into());
        }
        let sink: ITfLangBarItemSink = sink.ok()?.cast()?;
        *self.sink.borrow_mut() = Some(sink);
        // Only one sink is ever registered, so any fixed cookie works.
        Ok(1)
    }

    fn UnadviseSink(&self, _cookie: u32) -> Result<()> {
        *self.sink.borrow_mut() = None;
        Ok(())
    }
}

/// "About MinuxKey…": version, author, license and project page (the text is shared with macOS:
/// `minuxkey_frontend::about`), in a standard Windows message box.
fn show_about() {
    let title = HSTRING::from(minuxkey_frontend::about::title());
    let text = HSTRING::from(minuxkey_frontend::about::details());
    // SAFETY: zero-terminated strings alive for the call; the box belongs to the focused window
    // of this thread (or none).
    unsafe {
        MessageBoxW(Some(GetFocus()), &text, &title, MB_OK | MB_ICONINFORMATION);
    }
}
