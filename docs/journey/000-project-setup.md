# 000 — Project setup & constitution

**Date:** 2026-12-01

## What we did

1. Created the repository and initialized Spec Kit with the Claude Code integration:

   ```bash
   git init -b main
   specify init --here --integration claude --script sh
   ```

   This created:
   - `.specify/` — templates (`spec`, `plan`, `tasks`, `checklist`), helper scripts, and
     `memory/constitution.md`
   - `.claude/skills/speckit-*` — the `/speckit-*` commands for the AI agent

2. Ran `/speckit-constitution` to define the project principles
   ([constitution.md](../../.specify/memory/constitution.md), v1.0.0).

## Key decisions

| Decision | Why |
|---|---|
| Pure-Rust `minuxkey-core` with no OS dependencies | Test the hard part (Vietnamese rules) once, on any OS, with fast unit tests |
| Thin native frontends: TSF / InputMethodKit / IBus+Fcitx5 | Each OS has its own IME API; no cross-platform crate covers all three well |
| Test-first, table-driven typing tests | `"tieengs" → "tiếng"` style cases double as a readable spec |
| No network / telemetry / typed-text logging | An IME sees passwords; trust is the product |
| `unsafe` only in FFI crates, `forbid(unsafe_code)` in core | Keeps the learning-friendly core in safe Rust |
| MIT OR Apache-2.0 | Rust ecosystem convention |

## Why a constitution first?

Spec Kit's `/speckit-plan` runs a **Constitution Check** gate: every technical plan is
compared against these principles, and violations must be justified explicitly. Writing
them down before any feature means later decisions are made against a fixed reference.

## Rust concepts so far

None yet — no code. Toolchain setup:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh   # installs rustup, cargo, rustc
rustup component add clippy rustfmt
```

## Next step

First feature (001): Telex letter marks only. Run `/speckit-specify` describing *what* it
must do (not how) — see entry 001.

## Amendment: small features first

Decided to deliver small, demo-able slices instead of one big "engine" spec. Added the rule to
the constitution and created [ROADMAP.md](../../ROADMAP.md). Feature 001 is just Telex letter
marks (`aa → â`, `dd → đ`), no tones yet.
