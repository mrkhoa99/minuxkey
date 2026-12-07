# 014 — Linux input method (IBus)

Spec: [specs/014-linux-input-method](../../specs/014-linux-input-method/spec.md)

## Before the spec: IBus, and a split (2026-12-05)

With v0.2.0 out (macOS and Windows), Linux was next. Two choices first:

- **IBus or Fcitx5?** IBus is the default on GNOME (Ubuntu, Fedora), the shortest path to
  typing in gedit. The maintainer chose IBus; Fcitx5 is a possible later feature.
- **Split like Windows** (012/013): **014** is the input method with a developer install script,
  **015** the Linux package and release. "More settings" moved from 015 to 016, and every
  reference was renumbered in the same commit.

## Steps 1–3: specify, plan, tasks

- **`/speckit-specify`**: four stories. Typing (P1), on/off with VI/EN (P1), Telex/VNI and tone
  style (P2), developer install (P2). No open questions: the Windows spec's answers carried over
  (Ctrl+Shift, defaults, what is stored).
- **`/speckit-plan`** read IBus's own source (the D-Bus interface, the wire format, how the
  daemon finds the bus) and GNOME Shell's indicator code. The main decisions:
  - **Speak IBus's D-Bus protocol directly, in pure Rust, with `zbus`** (R1). An IBus engine is
    just a program that answers D-Bus calls. Binding the C library `libibus` would have meant
    GObject subclassing through `unsafe` FFI; with `zbus` the Linux frontend has **no `unsafe`
    at all**, the first of the three.
  - **zbus 5, not 6** (R2): zbus 6 needs Rust 1.89, and the workspace promises 1.85 (CI's `msrv`
    job checks it).
  - **The indicator**: GNOME shows the symbol of an IBus property named `InputMode` in the top
    bar, so MinuxKey publishes one with `VI` or `EN` (R8).
  - **Settings in a three-line text file** (R10), written by a background thread so a key
    press never waits for the disk.
- **`/speckit-tasks`**: 14 tasks, within the constitution's ~15.

## Step 4: implement

- **T001–T006**: the `minuxkey-linux` crate and its pure modules: key mapping, settings file,
  menu, bus address (tested on every OS), and the IBus wire format (tested on Linux).
  - The tests were written together with each module rather than strictly before it; all 21
    passed on the first run on the Mac. Running them on Linux, in a Docker container (OrbStack
    on the Mac), caught a real bug in the wire format: zvariant already wraps each element of a
    `Vec<Value>` (a D-Bus `av` array) in a variant, so wrapping them again myself sent IBus a
    variant inside a variant.
- **T007–T012**: the engine, factory, `main`, the install script, the toggle, the menu, password
  fields. All type-checked from the Mac with `cargo clippy --target aarch64-unknown-linux-gnu`.
- **T015 (added): an end-to-end test against a real ibus-daemon.** In an `ubuntu:24.04`
  container, a script starts a private ibus-daemon (own D-Bus session, temporary home) that knows
  MinuxKey's component file, and a small Python client, using IBus's own library, plays the app:
  it picks the engine, sends key events and records what would be inserted. It runs in CI
  (`linux (IBus)`) on every pull request. It found two bugs that no unit test could:
  1. **Words were lost on focus loss.** The plan (R6) was for MinuxKey to commit the word itself
     when a field loses focus, so the English-word check always runs. The test showed nothing
     arrived: IBus drops text an engine sends once the focus has gone. IBus's source shows the
     intended way: send the underlined word in *commit* mode, and IBus (or the app) commits it
     itself. MinuxKey now only forgets the word then; committing too would type it twice. The
     cost, written into FR-005 and the docs: a word ended by a click is committed as shown,
     without the English-word check.
  2. **Two properties had the wrong type**: `(b)` (a struct holding a bool) instead of `b`.
     ibus-daemon logged a GLib assertion; the test now fails on any such line in the log.
- The install script was tested in a container too, as a normal user with `sudo`: it found an
  `EXIT` trap that referred to a `local` variable already gone when the trap ran.

### For newcomers: Rust concepts in this feature

- **`#[cfg(target_os = "linux")]` and target-specific dependencies.** `zbus` is listed under
  `[target.'cfg(target_os = "linux")'.dependencies]`, and the `ibus` module that uses it is
  behind `#[cfg(target_os = "linux")]`. On macOS and Windows that code doesn't exist at all, so
  `cargo test --workspace` still builds there and runs the pure modules' tests.
- **`async fn` and `.await`.** zbus calls our D-Bus methods on its own executor thread. Each
  method is an `async fn`; `.await` marks the points where it waits (sending a signal). Rust's
  async functions do nothing until an executor runs them; zbus brings that executor.
- **Attribute macros.** `#[zbus::interface(name = "org.freedesktop.IBus.Engine")]` on an `impl`
  block reads our methods and writes the D-Bus plumbing: introspection, decoding arguments,
  encoding replies. `process_key_event` becomes `ProcessKeyEvent`. Methods marked
  `#[zbus(signal)]` have no body; the macro writes one that sends the signal. A side effect we
  met: the macro also generates public helper methods without doc comments, which the
  workspace's `missing_docs` lint rejects; making the modules private fixed it, since the lint
  only checks what other crates can reach.
- **`Arc<Mutex<T>>`.** Every text field has its own engine object, but the on/off mode and the
  settings are shared. `Arc` (atomically reference-counted) lets several owners hold the same
  value; `Mutex` lets one of them change it at a time. It is locked only to copy or set a few
  bytes. `lock()` returns an error if another thread panicked while holding it ("poisoned");
  `unwrap_or_else(PoisonError::into_inner)` takes the data anyway, which is safe for two enums
  and a bool.
- **Channels and a worker thread.** `std::sync::mpsc::channel()` gives a sender and a receiver:
  a queue between threads. The engine sends new settings and returns at once; a thread started
  with `thread::Builder::spawn(move || …)` receives them and writes the file. `move` makes the
  closure take ownership of what it uses, so the new thread owns the receiver.
- **`Option` chaining in parsers.** The settings and address-file parsers never fail; they use
  `split_once`, `strip_prefix`, `filter`, `map` and `unwrap_or` on `Option`s, and
  `let … else { continue }` to skip lines that don't fit.
- **Bit masks.** IBus describes held modifiers as bits of a `u32`. `state & CONTROL_MASK != 0`
  tests a bit, `state | bit` sets one, `state & !bit` clears one. IBus reports the state from
  *before* each key event, so the code adds or removes the key's own bit to know what is held
  *after* it.
- **`collect::<Result<Vec<_>, _>>()`**. Turning a list of `Result`s into one `Result` holding a
  list: the first error stops it. Used to build the menu, where any item could fail to encode.

## Device test (Ubuntu 26.04, VMware Fusion on Apple Silicon, 2026-12-07)

The maintainer first had Ubuntu 22.04; the container test passed there too (IBus 1.5.26), but the
device test ran on a new Ubuntu 26.04 VM. 26.04 has no X11 session, so X11 is untested.


- Installing, adding MinuxKey, the VI indicator, the menu and typing in Text Editor worked the
  first time.
- **About showed nothing.** The plan (R8) put the About text in the menu item's tooltip, to avoid
  a window toolkit, but GNOME Shell's input menu shows no tooltips. Choosing About now sends a
  desktop notification: a D-Bus call to `org.freedesktop.Notifications` on the session bus,
  made with the same `zbus`. The container test now plays the notification service too, and
  checks that About sends exactly one notification with the right text.
  - Rust: `thread::Builder::new().spawn(|| …)` runs the call on a short-lived thread, so a slow
    notification service never holds up a key press. The closure takes no data from the engine,
    so it needs no `move`.
- **Search boxes update only when a word ends** (GNOME search; the maintainer had seen the same in
  Chrome's address bar on macOS). This is expected: the underlined word isn't in the field until
  it ends, on every OS. It is now documented in the READMEs and release notes, and checked as row
  34 of the manual test. Typing without the underline became roadmap **017** (opt-in, per app),
  because correcting letters already sent to an app can lose or double them where MinuxKey can't
  read the app's text (terminals, some browser fields).

- **Typing stopped** after the VM showed its login screen: the VI menu lost MinuxKey's own
  items. Switching input sources away and back fixed it. Locking with Super+L didn't cause it;
  letting the screen blank and lock by itself did. Still open (manual-test row 35).
- **MinuxKey's error lines went nowhere.** Looking for them showed that ibus-daemon starts an
  engine with stderr sent to `/dev/null` unless the daemon runs with `--verbose`. So the session
  log was empty even if MinuxKey had complained, and the container test's check for error lines
  could never fail. Now MinuxKey also writes to the systemd journal (`journalctl -b -t
  minuxkey`), logs when it starts and exits, and the test runs ibus-daemon with `--verbose`; a
  deliberate About failure now fails the test, as it should.
  - Rust: `std::os::unix::net::UnixDatagram` sends one message to a Unix socket; the journal
    reads each datagram as one entry of `FIELD=value` lines. No crate needed.
  - Rust: `std::panic::set_hook` replaces what happens when the program panics (Rust's crash).
    MinuxKey's hook logs only the file and line, never the panic's message, which could quote
    data.

- **Results**: typing, Ctrl+S right after a word, Ctrl+Shift, the menu, About, install and
  reinstall passed in Text Editor on Wayland. The trace also showed how GNOME handles the lock
  screen: for each password box it switches MinuxKey off and IBus creates a fresh engine, and
  one engine serves every app (IBus moves it between fields and sends each field's type).

## Code review of the pull request (2026-12-07)

- **Calls could be handled out of order.** zbus runs each incoming D-Bus call as its own task
  unless the interface says `spawn = false`; IBus doesn't wait for one key's reply before
  sending the next, so two fast keys (or a key and a focus change) could race. The Engine
  interface now has `spawn = false`. A new container check sends a burst of keys without
  waiting; it passed with and without the setting (that ibus-daemon passes calls on one at a
  time), so it guards the result rather than proving the race.
- **Keypad digits** (`KP_0`–`KP_9`) now count as digits, so VNI works from the keypad as on
  macOS and Windows.
- **Caps Lock** pressed while holding Ctrl+Shift now cancels the on/off shortcut.
- `dev-install.sh --purge` now finds the settings folder the way MinuxKey does (a relative
  `XDG_CONFIG_HOME` is ignored); the bus-address rules now match IBus's for an empty
  `WAYLAND_DISPLAY` and a `DISPLAY` without `:`; a stray Python bytecode file was removed and
  `__pycache__/` ignored.
- **CI on Windows** failed: a test used `/x/config` as an absolute path, which it isn't on
  Windows. The test now uses the system's temp folder.

## Status

✅ Device-tested on Ubuntu 26.04 (Wayland), 2026-12-07: [results](../linux/manual-test.md#results).
CI builds and tests it on x86_64 and ARM64 and types into it through a real ibus-daemon. Still
open: X11 (on a 24.04 machine), other apps (Firefox, Terminal, Qt, VS Code), and the one stop
after an idle lock (row 35).
