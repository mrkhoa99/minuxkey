<!--
Sync Impact Report (1.0.1, 2026-12-01)
==================
Version change: 1.0.0 → 1.0.1 (PATCH: clarification)
Modified: Technology Constraints — MSRV is declared via `rust-version` in Cargo.toml;
  `rust-toolchain.toml` tracks the stable channel (idiomatic Rust; found by /speckit-analyze D2).
Templates: no changes required.

Sync Impact Report (1.0.0)
==================
Version change: (template) → 1.0.0
Modified principles: n/a (initial ratification)
Added principles:
  I. Platform-Agnostic Core Engine
  II. Test-First Engine Development (NON-NEGOTIABLE)
  III. Correct Vietnamese, Unicode-First
  IV. Privacy & Safety by Default (NON-NEGOTIABLE)
  V. Idiomatic, Learnable Rust
  VI. Responsive Under Every Keystroke
  VII. Spec-Driven & Transparent Development
Added sections: Technology Constraints; Development Workflow & Quality Gates (incl. "Small features first"); Governance
Removed sections: none
Templates:
  ✅ .specify/templates/plan-template.md — "Constitution Check" gates are derived from this file
     at plan time; no edit required.
  ✅ .specify/templates/spec-template.md — no mandatory section changes required.
  ⚠ .specify/templates/tasks-template.md — says tests are OPTIONAL; Principle II overrides this
     for `minuxkey-core` (engine tests are always required). Generated tasks MUST include them.
  ✅ README.md, docs/journey/ — created alongside this constitution.
Deferred TODOs: none
-->

# MinuxKey Constitution

## Core Principles

### I. Platform-Agnostic Core Engine

All Vietnamese input logic (Telex/VNI parsing, tone and diacritic placement, spelling
validation, undo/restore) MUST live in a single pure-Rust library crate (`minuxkey-core`).

- The core crate MUST NOT depend on any OS API, GUI toolkit, file system, network, or clock.
  It is a deterministic function of (state, key event) → (new state, edit actions).
- Platform frontends (Windows TSF, macOS InputMethodKit, Linux IBus/Fcitx5) MUST be thin
  adapters that translate native key events into core events and core actions into native
  text edits. No Vietnamese-language rule may be implemented in a frontend.
- Configuration (input method, tone style, toggles) is passed into the core as plain data.

Rationale: one engine, tested once, behaves identically on three operating systems.

### II. Test-First Engine Development (NON-NEGOTIABLE)

- Every behavior of `minuxkey-core` MUST be covered by tests written before the
  implementation (Red → Green → Refactor).
- Typing behavior MUST be specified as table-driven cases: `keystrokes → expected text`
  (e.g. `"tieengs" → "tiếng"` in Telex, `"tie6ng1" → "tiếng"` in VNI).
- Edge cases (backspace, restore on invalid word, uppercase, mixed-language words)
  MUST have explicit cases; property-based tests SHOULD guard invariants such as
  "output is always valid NFC" and "engine never panics on any key sequence".
- Platform frontends MUST at minimum have a documented manual test checklist per OS;
  automated tests are added where the platform makes it practical.

Rationale: an IME is used for every keystroke a user types; regressions are immediately
visible and erode trust.

### III. Correct Vietnamese, Unicode-First

- Output MUST be Unicode; precomposed NFC is the default. Legacy encodings (TCVN3, VNI-Win)
  are out of scope unless a spec explicitly adds them.
- Tone mark placement MUST follow a documented rule set, with both "old style" (hòa) and
  "new style" (hoà) selectable.
- The engine MUST NOT corrupt text that is not Vietnamese: when a keystroke sequence cannot
  form a valid Vietnamese syllable, the engine MUST be able to restore the raw keystrokes
  (e.g. typing English words with Telex enabled).

Rationale: correctness of the language is the product.

### IV. Privacy & Safety by Default (NON-NEGOTIABLE)

An IME sees everything a user types, including passwords.

- The software MUST NOT make network requests, collect telemetry, or persist typed text.
- Logs MUST NOT contain typed characters, not even at debug level, unless a developer
  explicitly enables a local-only debug build flag.
- `unsafe` Rust is allowed ONLY inside platform FFI crates. Every `unsafe` block MUST carry a
  `// SAFETY:` comment explaining why the invariants hold. `minuxkey-core` MUST be
  `#![forbid(unsafe_code)]`.
- Dependencies MUST be justified in the plan and checked with `cargo deny` / `cargo audit`.

Rationale: users must be able to trust an input method with their secrets.

### V. Idiomatic, Learnable Rust

This project doubles as a public Rust learning journey.

- Code MUST pass `cargo fmt --check` and `cargo clippy -- -D warnings` on stable Rust.
- Prefer clear, idiomatic code (enums, `match`, `Result`, iterators, ownership) over clever
  generics, macros, or lifetimes. Advanced techniques MUST be justified in the plan.
- Public items MUST have `///` doc comments; non-obvious Rust concepts SHOULD get a short
  explanatory comment for readers who are new to Rust.
- No `unwrap()`/`expect()` in non-test code paths that handle user input; errors are
  handled with `Result` and a typed error enum.

Rationale: contributors and learners must be able to read and extend the code.

### VI. Responsive Under Every Keystroke

- Processing a single key event in `minuxkey-core` MUST complete in under 1 ms (p99) on a
  typical laptop, verified by a benchmark (`criterion`) once the engine exists.
- Frontends MUST NOT block the OS input thread (no I/O, locks held across calls, or
  sleeping in the key handler).
- Memory use of the running IME SHOULD stay under 30 MB.

Rationale: perceptible input lag makes an IME unusable.

### VII. Spec-Driven & Transparent Development

- Every feature MUST go through the Spec Kit flow: `/speckit-specify` → (`/speckit-clarify`)
  → `/speckit-plan` → `/speckit-tasks` → (`/speckit-analyze`) → `/speckit-implement`.
  Artifacts live in `specs/NNN-feature-name/` and are committed.
- Specs describe WHAT and WHY (user-facing behavior); technology choices belong in plans.
- Each feature MUST add an entry to `docs/journey/` recording the commands run, key
  decisions, and Rust concepts learned, so others can follow how the project was built.

Rationale: the project is also a reference for using Spec Kit on a real Rust codebase.

## Technology Constraints

- Language: Rust, stable channel, edition 2024. `rust-toolchain.toml` MUST select the stable
  channel; the MSRV MUST be declared as `rust-version` in the workspace `Cargo.toml`.
- Layout: a Cargo workspace. `crates/minuxkey-core` (engine), plus one crate per platform
  frontend (e.g. `crates/minuxkey-macos`, `crates/minuxkey-windows`, `crates/minuxkey-linux`)
  and optional shared crates (config, settings UI) added only when a spec requires them.
- Target platforms: Windows 10+, macOS 13+, Linux with IBus or Fcitx5 (X11 and Wayland).
- Input methods: Telex and VNI are in scope for v1; additional methods require a spec.
- License: open source (MIT OR Apache-2.0, the Rust ecosystem convention), all dependencies
  MUST be license-compatible.

## Development Workflow & Quality Gates

- **Small features first.** Each spec MUST describe one small, independently demonstrable
  increment (target: implementable in a few days, roughly ≤ 15 tasks). If `/speckit-tasks`
  produces more, the spec MUST be split. Every feature MUST end with something a person can
  run and see (a test suite, a CLI demo, or a working IME on one OS).
- Features are delivered in the order in `ROADMAP.md`; the engine is proven through a CLI
  before any OS integration, and one OS frontend ships before the next is started.
- Work happens on a feature branch per spec (`NNN-feature-name`), merged via pull request.
- CI MUST run on Windows, macOS, and Linux: `cargo fmt --check`, `cargo clippy -D warnings`,
  `cargo test --workspace`, and `cargo deny check`.
- A pull request MUST link its spec, keep tasks in `tasks.md` checked off as completed, and
  update the journey entry.
- Commits follow Conventional Commits (`feat:`, `fix:`, `docs:`, `test:`, `refactor:`).

## Governance

- This constitution supersedes other practices. Plans MUST pass the "Constitution Check"
  gate; any violation MUST be justified in the plan's Complexity Tracking table.
- Amendments are made through `/speckit-constitution`, in a pull request that explains the
  change and its impact on existing specs.
- Versioning: MAJOR for removing or redefining a principle, MINOR for adding a principle or
  section, PATCH for clarifications.
- Reviewers MUST check principles II (tests), IV (privacy/unsafe), and V (lint/idioms) on
  every pull request.

**Version**: 1.0.1 | **Ratified**: 2026-12-01 | **Last Amended**: 2026-12-01
