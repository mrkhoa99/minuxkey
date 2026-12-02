//! Which input source is selected, from Apple's Text Input Sources API (Carbon, research R14).
//!
//! The one thing MinuxKey asks: "is MinuxKey the selected input source?", to show its menu-bar
//! icon only then. These functions have no Objective-C interface, so they are declared below
//! and called directly (FFI). They are part of the Carbon framework, which ships with macOS.

use std::ffi::c_void;

use objc2_foundation::{NSBundle, NSString};

/// Posted by macOS (to every process) when the user selects another input source.
pub(super) const SELECTED_SOURCE_CHANGED: &str =
    "com.apple.Carbon.TISNotifySelectedKeyboardInputSourceChanged";

// An `extern "C"` block declares functions written in C, with their C signatures. Rust can't
// check them, so the block is `unsafe extern` and every call is `unsafe`. Core Foundation types
// (`TISInputSourceRef`, `CFStringRef`, …) are opaque pointers here: `*mut c_void`.
#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    /// The selected keyboard input source. The caller owns the result ("Copy" rule) and must
    /// release it with `CFRelease`. May be null.
    fn TISCopyCurrentKeyboardInputSource() -> *mut c_void;
    /// A property of `source`, *not* owned by the caller ("Get" rule). May be null.
    fn TISGetInputSourceProperty(source: *mut c_void, key: *const c_void) -> *const c_void;
    /// The key of the "bundle ID" property: a `CFStringRef` constant.
    static kTISPropertyBundleID: *const c_void;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    /// Releases a Core Foundation object owned by the caller.
    fn CFRelease(object: *const c_void);
}

/// Whether the selected input source belongs to MinuxKey (its input method or one of its
/// modes: they all carry MinuxKey's bundle identifier).
pub(super) fn is_minuxkey_selected() -> bool {
    let Some(ours) = NSBundle::mainBundle().bundleIdentifier() else {
        return false;
    };
    // SAFETY: `TISCopyCurrentKeyboardInputSource` takes no arguments and returns an owned
    // reference or null; we check for null and release it exactly once below.
    let source = unsafe { TISCopyCurrentKeyboardInputSource() };
    if source.is_null() {
        return false;
    }
    // SAFETY: `source` is a valid input source (non-null, owned until `CFRelease` below) and
    // `kTISPropertyBundleID` is the documented key constant, read once here.
    let bundle_id = unsafe { TISGetInputSourceProperty(source, kTISPropertyBundleID) };
    let selected = if bundle_id.is_null() {
        // Keyboard layouts such as ABC have no bundle identifier.
        false
    } else {
        // SAFETY: the bundle ID property is a `CFStringRef`, and a `CFString` *is* an `NSString`
        // ("toll-free bridged"), so the pointer may be read as `&NSString`. It belongs to
        // `source`, which outlives this borrow (released after it).
        let bundle_id: &NSString = unsafe { &*bundle_id.cast::<NSString>() };
        *bundle_id == *ours
    };
    // SAFETY: we own `source` (the "Copy" rule) and don't use it after this.
    unsafe { CFRelease(source) };
    selected
}
