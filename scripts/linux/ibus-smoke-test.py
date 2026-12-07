#!/usr/bin/env python3
"""Types into MinuxKey through a real ibus-daemon and checks what an app would receive.

Run by scripts/linux/ibus-smoke-test.sh, which starts a private ibus-daemon that knows the
MinuxKey component (specs/014-linux-input-method, quickstart "Automated"). The client here plays
the app: it creates an input context, picks the `minuxkey` engine and sends key events.

Exit status 0 when every check passes; each failure is printed.
"""
import sys
import time

import gi

gi.require_version("IBus", "1.0")
from gi.repository import Gio, GLib, IBus  # noqa: E402

RELEASE = IBus.ModifierType.RELEASE_MASK
CTRL = IBus.ModifierType.CONTROL_MASK
SHIFT = IBus.ModifierType.SHIFT_MASK
KEYSYMS = {" ": 0x20, "\b": 0xFF08}
CONTROL_L, SHIFT_L = 0xFFE3, 0xFFE1

commits = []
mode_symbols = []
notifications = []
failures = []


def pump(seconds=0.05):
    """Lets GLib deliver the signals IBus sent."""
    end = time.time() + seconds
    context = GLib.MainContext.default()
    while time.time() < end:
        while context.iteration(False):
            pass
        time.sleep(0.005)


def on_props(_ic, props):
    for i in range(64):
        prop = props.get(i)
        if prop is None:
            break
        if prop.get_key() == "InputMode":
            mode_symbols.append(prop.get_symbol().get_text())


def on_prop(_ic, prop):
    if prop.get_key() == "InputMode":
        mode_symbols.append(prop.get_symbol().get_text())


# Stands in for the desktop's notification service (GNOME Shell), on the private session bus:
# records what MinuxKey's About item shows.
NOTIFICATIONS_XML = """<node><interface name="org.freedesktop.Notifications">
<method name="Notify"><arg type="s"/><arg type="u"/><arg type="s"/><arg type="s"/>
<arg type="s"/><arg type="as"/><arg type="a{sv}"/><arg type="i"/>
<arg type="u" direction="out"/></method></interface></node>"""


def on_notify(_conn, _sender, _path, _iface, _method, params, invocation):
    _app, _id, _icon, summary, body = params.unpack()[:5]
    notifications.append((summary, body))
    invocation.return_value(GLib.Variant("(u)", (len(notifications),)))


session = Gio.bus_get_sync(Gio.BusType.SESSION, None)
session.register_object(
    "/org/freedesktop/Notifications",
    Gio.DBusNodeInfo.new_for_xml(NOTIFICATIONS_XML).interfaces[0],
    on_notify,
    None,
    None,
)
Gio.bus_own_name_on_connection(
    session, "org.freedesktop.Notifications", Gio.BusNameOwnerFlags.NONE, None, None
)

IBus.init()
bus = IBus.Bus()
if not bus.is_connected():
    sys.exit("no IBus bus")
ic = bus.create_input_context("minuxkey-smoke-test")
ic.set_capabilities(
    IBus.Capabilite.PREEDIT_TEXT | IBus.Capabilite.FOCUS | IBus.Capabilite.PROPERTY
)
ic.connect("commit-text", lambda _ic, text: commits.append(text.get_text()))
ic.connect("register-properties", on_props)
ic.connect("update-property", on_prop)
ic.focus_in()
# Pick MinuxKey the way the desktop's panel does: as the engine for every input context.
# (IBus 1.5.34, Ubuntu 26.04, refuses an input context's own SetEngine while its default
# "use-global-engine" setting is on: "Cannot set engines when use-global-engine is enabled".)
if not bus.set_global_engine("minuxkey"):
    sys.exit("IBus refused to select the minuxkey engine")
pump(0.5)


def key(keyval, state=0):
    consumed = ic.process_key_event(keyval, 0, state)
    pump()
    return consumed


def type_text(text):
    """Presses and releases each key; returns which presses MinuxKey consumed."""
    consumed = []
    for ch in text:
        keyval = KEYSYMS.get(ch, ord(ch))
        consumed.append(key(keyval))
        key(keyval, RELEASE)
    return consumed


def toggle():
    """Ctrl+Shift pressed and released alone. IBus reports the state from before each event."""
    key(CONTROL_L)
    key(SHIFT_L, CTRL)
    key(SHIFT_L, CTRL | SHIFT | RELEASE)
    key(CONTROL_L, CTRL | RELEASE)


def check(name, expected_commits, action):
    """Runs `action` and compares the text committed meanwhile."""
    del commits[:]
    action()
    pump(0.2)
    if commits != expected_commits:
        failures.append(f"{name}: expected {expected_commits}, got {commits}")
    else:
        print(f"ok   {name}")


engine = ic.get_engine()
if engine is None or engine.get_name() != "minuxkey":
    sys.exit("the minuxkey engine was not selected")

check("telex", ["tiếng", "việt"], lambda: type_text("tieesng vieetj "))
check("restore English word", ["class"], lambda: type_text("class "))
check("backspace", ["vịt"], lambda: type_text("vieetj\b\bt "))
check("uppercase", ["VIỆT"], lambda: type_text("VIEETJ "))


def ctrl_s():
    type_text("vieet")
    if key(ord("s"), CTRL):
        failures.append("ctrl+s: MinuxKey consumed the shortcut")
    key(ord("s"), CTRL | RELEASE)


check("ctrl+s commits first", ["vieet"], ctrl_s)


def toggled_off():
    toggle()
    if any(type_text("tieesng ")):
        failures.append("toggle: keys consumed while off")
    toggle()


check("toggle off passes keys through", [], toggled_off)
if mode_symbols[-2:] != ["EN", "VI"]:
    failures.append(f"indicator: expected EN then VI, got {mode_symbols[-2:]}")
else:
    print("ok   indicator VI/EN")


def vni_old():
    ic.property_activate("method.vni", IBus.PropState.CHECKED)
    ic.property_activate("tone.old", IBus.PropState.CHECKED)
    pump(0.2)
    type_text("tie6ng1 hoa2 ")
    ic.property_activate("method.telex", IBus.PropState.CHECKED)
    ic.property_activate("tone.new", IBus.PropState.CHECKED)
    pump(0.2)


check("menu: VNI and old style", ["tiếng", "hòa"], vni_old)


def focus_out():
    type_text("vieetj")
    ic.focus_out()
    pump(0.2)
    ic.focus_in()


def fast_typing():
    """Sends every key without waiting for MinuxKey's answer, as IBus may: the engine must still
    handle them in order. (This ibus-daemon passes the calls on one at a time, so the check also
    passed without the engine's `spawn = false`; it guards the result, not that setting.)"""
    for ch in "tieesng vieetj ":
        keyval = KEYSYMS.get(ch, ord(ch))
        ic.process_key_event_async(keyval, 0, 0, -1, None, None, None)
        ic.process_key_event_async(keyval, 0, RELEASE, -1, None, None, None)
    pump(1.0)


check("fast typing keeps the order", ["tiếng", "việt"], fast_typing)


def about():
    ic.property_activate("about", IBus.PropState.UNCHECKED)
    pump(1.0)


check("about: no text typed", [], about)
if len(notifications) == 1 and notifications[0][0].startswith("MinuxKey ") and (
    "github.com/mrkhoa99/minuxkey" in notifications[0][1]
):
    print("ok   about shows a notification")
else:
    failures.append(f"about: expected one MinuxKey notification, got {notifications}")


check("focus out commits the word once", ["việt"], focus_out)


def reset():
    type_text("chaof")
    ic.reset()


check("reset commits the word once", ["chào"], reset)


def password():
    ic.set_content_type(IBus.InputPurpose.PASSWORD, 0)
    pump(0.1)
    if any(type_text("aas")):
        failures.append("password: keys consumed")
    ic.set_content_type(IBus.InputPurpose.FREE_FORM, 0)
    pump(0.1)


check("password field gets raw keys", [], password)
check("typing again after the password field", ["ấ"], lambda: type_text("aas "))

# Destroying the input context makes IBus destroy the engine (research R3).
ic.destroy()
pump(0.5)

for failure in failures:
    print(f"FAIL {failure}")
sys.exit(1 if failures else 0)
