# Research: Telex Letter Marks

Each decision has a **Rust concept** note, since this project is also a Rust learning journey.

## R1 — Represent the word as structured letters, not a `String`

- **Decision**: The engine keeps `Vec<Letter>`, where `Letter { base: char, upper: bool, mark: Mark }`.
  Final characters (`ơ`, `Đ`) are produced only when rendering.
- **Rationale**: Adding a mark means changing one field (`letter.mark = Mark::Horn`) instead of
  string surgery on multi-byte UTF-8. Future features slot in cleanly: tones (002) add a `tone`
  field, backspace (003) pops a letter, free placement (007) searches the vec backwards for a
  matching base, and restore (004) needs the raw keys, which are kept alongside.
- **Alternatives considered**: Editing a `String` in place. Rejected: Vietnamese letters are 2–3
  bytes in UTF-8, so in-place edits are error-prone and every rule would have to "un-render"
  characters first.
- **Rust concept**: `struct`, `enum`, `Vec<T>`, and the `#[derive(Debug, Clone, Copy, PartialEq, Eq)]`
  traits. Why `String` indexing by position is not allowed (UTF-8).

## R2 — Rendering to precomposed NFC with a lookup `match`

- **Decision**: `fn render(base, mark, upper) -> char` is an exhaustive `match` over the 7
  (base, mark) combinations, plus a fallback that returns the base letter. Upper case comes
  from `char::to_uppercase`, which is correct for all these letters (`ơ` → `Ơ`, `đ` → `Đ`).
- **Rationale**: Precomposed characters (U+01A1 `ơ`, U+0111 `đ`, …) are NFC by definition
  (FR-006). A `match` is explicit, readable, and compiles to a jump table. No Unicode library
  is needed at runtime.
- **Alternatives considered**: Base + combining marks, then normalizing with the
  `unicode-normalization` crate. Rejected: it adds a runtime dependency for 7 characters.
  Note: `đ` has no combining form, so a table is needed anyway.
- **Rust concept**: `match` exhaustiveness, `char` as a Unicode scalar value, and why
  `to_uppercase()` returns an iterator.

## R3 — Telex rules as data-driven functions

- **Decision**: `telex.rs` exposes `fn apply_mark_key(word: &mut [Letter], key: char) -> bool`.
  It returns `true` if the key was absorbed as a mark. Rules:
  1. `w` after `u`,`o` (both unmarked) → both get `Mark::Horn` (clarification Q1 = B).
  2. Key equal to the previous letter's base (case-insensitive), with `a`,`e`,`o` → `Circumflex`
     and `d` → `Stroke`, only if that letter has no mark yet.
  3. `w` after `a` → `Breve`; after `o`/`u` → `Horn`, only if unmarked.
  4. Otherwise `false`, and the key is appended as a plain letter.
- **Rationale**: Each rule maps to a spec line and a few test cases. "Only if unmarked" gives
  the spec's edge case `aaa` → `âa` with no extra code. Checking only the last 1–2 letters is
  the "adjacent only" scope. Free placement (007) later replaces this lookup with a
  backwards search.
- **Alternatives considered**: A state machine or regex over the raw keystrokes. Rejected:
  harder to extend to tones and free placement, and harder for newcomers to read.
- **Rust concept**: borrowing (`&mut [Letter]` slice vs owning a `Vec`), slice patterns
  (`[.., prev]`, `[.., u, o]`), `Option`, early `return`.

## R4 — Engine API: one key in, one outcome out

- **Decision**: `Engine::process_key(&mut self, key: char) -> KeyOutcome` with
  `enum KeyOutcome { Composing, WordEnded { word: String, key: char } }`. `Engine::preedit()`
  returns the rendered word in progress. One convenience function, `transform_text(&str)`,
  serves tests and the CLI. A separate `transform_word` was dropped because it would be
  identical (found by /speckit-analyze A1).
- **Rationale**: This matches how OS IME APIs work: show "preedit" text while composing, then
  commit it at a boundary. Features 005, 012 and 014 can map it straight onto InputMethodKit, TSF, and
  IBus. Word boundary = any `char` that is not ASCII alphabetic (FR-005, FR-007).
- **Alternatives considered**: Returning a full "edit script" (delete N, insert S). Deferred:
  frontends may need it later, and it can be derived from preedit before/after.
- **Rust concept**: `&mut self` methods, enums carrying data, `String` vs `&str`, and why
  `preedit()` returns an owned `String` here.

## R5 — CLI reads lines with std only

- **Decision**: `minuxkey-cli` uses `std::io::stdin().lock().lines()` and writes
  `transform_text(&line)` to a locked, buffered stdout. It takes no flags in 001, so `clap`
  is not needed. I/O errors exit with code 1 and a message on stderr. Broken pipe exits quietly.
- **Rationale**: Covers interactive and piped input (FR-008) with zero dependencies.
- **Alternatives considered**: `clap` for arguments. Deferred to feature 008 (`--method vni`).
  `rustyline` for live per-key editing. Out of scope (spec assumption: line-based demo).
- **Rust concept**: `Result` and the `?` operator, `fn main() -> ExitCode`, `BufRead`, and
  iterator chains.

## R6 — Testing strategy

- **Decision**:
  - `tests/telex_table.rs`: a `const CASES: &[(&str, &str)]` with ≥ 50 entries, looped through
    with a helpful failure message. It covers stories 1–2 and every edge case in the spec.
  - `tests/properties.rs` (proptest): for any string of up to 32 chars, `transform_text` never
    panics, the output `is_nfc()`, and ASCII text with none of `a e o d w` passes through unchanged.
  - Engine unit tests: `preedit()` after each key (FR-002 "correct after every keystroke").
  - `minuxkey-cli/tests/cli.rs`: runs the binary via `env!("CARGO_BIN_EXE_minuxkey-cli")`,
    pipes `ddaau\nddi hocj\n`, and asserts the output.
- **Rationale**: Table tests are the readable executable spec (constitution II). Property
  tests cover SC-003.
- **Rust concept**: `#[test]`, `assert_eq!`, integration tests in `tests/` vs unit tests in
  `mod tests`, dev-dependencies, the `proptest!` macro.

## R7 — Benchmark and dependency policy

- **Decision**: A `criterion` bench feeds `"dduowngf"`-style words through `process_key`.
  The target is < 1 ms per key, expected to be well under 1 µs. `deny.toml` allows the MIT,
  Apache-2.0, Unicode-3.0 and BSD licenses and denies known advisories. All three external
  crates are dev-only.
- **Rationale**: Constitution VI requires a benchmark once the engine exists, and IV requires
  justified, audited dependencies.
- **Alternatives considered**: Timing inside a `#[test]`. Rejected because it is noisy.
- **Rust concept**: `[dev-dependencies]`, `cargo bench`, `std::hint::black_box`.

## R8 — Toolchain

- **Decision**: `rust-toolchain.toml` with `channel = "stable"` and components `rustfmt`,
  `clippy`. Workspace `rust-version = "1.85"` and `edition = "2024"`. Workspace-level
  `[workspace.lints]` sets `unsafe_code = "forbid"`, `clippy::unwrap_used = "warn"` (outside
  tests), and `missing_docs = "warn"` for core.
- **Rationale**: Everyone (and CI later) gets the same toolchain automatically. Lints enforce
  the constitution mechanically.
- **Install**: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`, then
  `cargo install cargo-deny`.
