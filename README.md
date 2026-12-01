# MinuxKey

A cross-platform Vietnamese input method (IME) for **Windows, macOS and Linux**, written in **Rust**.

> 🚧 Early stage. This project is being built in the open with
> [GitHub Spec Kit](https://github.com/github/spec-kit) (spec-driven development), and it is
> also a Rust learning journey. Every step is recorded so you can follow along.

## Try it

Features 001 (letter marks), 002 (tones) and 003 (Backspace & cancel) work as a command-line demo.
The macOS input method is roadmap item 005.

```bash
# 1. Install Rust (once): https://rustup.rs
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 2. Clone and run the demo. Type words, press Enter, Ctrl-D to quit
cargo run -q -p minuxkey-cli
```

```text
tieengs vieetj   →  tiếng việt
dduowcj nguowif  →  được người
hoaf muaf        →  hoà mùa       (new-style tone placement)
CHAAN            →  CHÂN
```

Or pipe text through it: `printf 'ddaau\n' | cargo run -q -p minuxkey-cli`.

| Telex keys | `aa` | `aw` | `ee` | `oo` | `ow` | `uw` | `uow` | `dd` |
|---|---|---|---|---|---|---|---|---|
| Result | â | ă | ê | ô | ơ | ư | ươ | đ |

| Tone keys | `s` | `f` | `r` | `x` | `j` | `z` |
|---|---|---|---|---|---|---|
| Tone | sắc `á` | huyền `à` | hỏi `ả` | ngã `ã` | nặng `ạ` | remove |

Type the tone key anywhere after the vowel, usually at the end of the word. The tone is placed
on the correct vowel automatically and moves if needed as you keep typing.

**English words come out as typed.** As soon as a word can't be Vietnamese, you get back the
keys you typed, so you don't need to switch Telex off for English:

| Keys | `text` | `class` | `fix` | `address` | `keep` |
|---|---|---|---|---|---|
| Result | text | class | fix | address | keep |

This uses Vietnamese spelling rules, not a dictionary, so English words that are also valid
Vietnamese spelling stay Vietnamese (`mix` → `mĩ`). Run the demo with `--no-restore` to see the
Telex rules alone (`text` → `tẽt`).

**Changed your mind?** Press the same key again to cancel a mark or tone and type the letter.
After a cancel, the word is kept exactly as you see it:

| Keys | `ass` | `aaa` | `ddd` | `hass` | `bosss` | `cofffee` |
|---|---|---|---|---|---|---|
| Result | as | aa | dd | has | boss | coffee |

**Backspace** removes the last character of the word you're typing (`hoà` → `hò`). The demo runs
in a terminal, which handles the real Backspace key itself, so type `\b` instead:
`hoaf\b` → `hò`.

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
