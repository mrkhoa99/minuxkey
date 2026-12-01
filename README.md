# MinuxKey

A cross-platform Vietnamese input method (IME) for **Windows, macOS and Linux**, written in **Rust**.

> 🚧 Early stage. This project is being built in the open with
> [GitHub Spec Kit](https://github.com/github/spec-kit) (spec-driven development), and it is
> also a Rust learning journey. Every step is recorded so you can follow along.

## Try it

Feature 001 (Telex letter marks) works as a command-line demo. No OS integration yet.

```bash
# 1. Install Rust (once): https://rustup.rs
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 2. Clone and run the demo. Type words, press Enter, Ctrl-D to quit
cargo run -q -p minuxkey-cli
```

```text
dduowng      →  đương
CHAAN        →  CHÂN
ddi hocj     →  đi hocj      (tone marks come in feature 002)
```

Or pipe text through it: `printf 'ddaau\n' | cargo run -q -p minuxkey-cli`.

| Telex keys | `aa` | `aw` | `ee` | `oo` | `ow` | `uw` | `uow` | `dd` |
|---|---|---|---|---|---|---|---|---|
| Result | â | ă | ê | ô | ơ | ư | ươ | đ |

Run the tests: `cargo test --workspace`.

## Goals

- Telex and VNI typing, Unicode (NFC) output, old/new tone placement styles
- One shared engine (`minuxkey-core`) with thin native frontends:
  Windows TSF, macOS InputMethodKit, Linux IBus / Fcitx5
- Private by design: no network, no telemetry, never logs what you type

The non-negotiable rules are in the [constitution](.specify/memory/constitution.md).

## Follow the journey

| Where | What you'll find |
|---|---|
| [`ROADMAP.md`](ROADMAP.md) | Ordered list of small features and their status |
| [`docs/journey/`](docs/journey/) | Step-by-step log: Spec Kit commands run, decisions, Rust concepts learned |
| [`.specify/memory/constitution.md`](.specify/memory/constitution.md) | Project principles that every plan is checked against |
| `specs/NNN-feature/` | `spec.md` → `plan.md` → `tasks.md` for each feature |

## The Spec Kit workflow used here

```
/speckit-constitution   project principles (done once, amended rarely)
/speckit-specify        WHAT and WHY of a feature  → specs/NNN-x/spec.md
/speckit-clarify        resolve ambiguities        (optional)
/speckit-plan           HOW: tech, architecture    → plan.md, research.md, data-model.md
/speckit-tasks          ordered task list          → tasks.md
/speckit-analyze        consistency check          (optional)
/speckit-implement      execute the tasks
```

## License

Dual-licensed under MIT or Apache-2.0, at your option.
