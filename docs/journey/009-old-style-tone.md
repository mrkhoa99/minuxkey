# 009 — Old-style tone placement option

**Branch:** `009-old-style-tone` · **Spec:** [specs/009-old-style-tone/spec.md](../../specs/009-old-style-tone/spec.md)

## Step 1 — `/speckit-specify` (2026-12-02)

The roadmap entry was one line: "`hòa` vs `hoà`, CLI flag". Running the pair words through the
current demo first showed how narrow the difference is: only words whose vowels are exactly
`oa`, `oe` or `uy` with nothing after them (`hòa`, `khỏe`, `thủy`). With a final consonant
(`hoàn`) or a third vowel (`ngoài`, `khuỷu`) both styles agree.

What Spec Kit produced: 2 stories (choose old style; everything else stays the same), 8
requirements, 4 success criteria, **no clarifications**.

## Step 2 — `/speckit-plan` (2026-12-02)

Key decision: **old style is new style minus one rule.** Rule 4 of 002 ("`oa`, `oe`, `uy` → the
second vowel") exists only in new style. Without it, the six rules already give every old-style
result: two open vowels → the first (`hòa`), a final consonant → the last (`hoàn`), three vowels
→ the middle (`ngoài`). No new rule to write or test.

`ToneStyle { New, Old }` joins `InputMethod` in `Config`; the CLI gets `--tone-style new|old`.

## Step 3 — `/speckit-tasks` (2026-12-02)

[tasks.md](../../specs/009-old-style-tone/tasks.md): **8 tasks**. The check on the 270 words of
004 lists every word allowed to differ in old style by hand, so an unexpected change elsewhere
fails the test.

## Step 4 — `/speckit-implement` (2026-12-02)

All 8 tasks done in four commits.

**What implementation found:**
1. **Three words out of 270.** In old style only `khỏe`, `thúy` and `hóa` differ from new style,
   all open `oa`/`oe`/`uy`, exactly as predicted. No placement fix was needed.
2. **"Has a vowel" was asking the wrong question.** The engine checked for a vowel by asking
   where the tone would go. That answer now depends on the style, while having a vowel doesn't,
   so those checks ask for the vowel group instead.
3. **The second CLI option made the parser general.** Copying the `--method` code for
   `--tone-style` would have duplicated the `--name value` / `--name=value` handling, so the loop
   now splits any argument at `=` and takes the value from the same argument or the next one.
4. **The 008 lesson held**: the new usage-error tests send no input, so they can't race the exit.

Numbers: 167 tests; properties with a random method *and* tone style hold for 10,000 cases.

Rust concepts used:
- **Match guards with an enum**: `[first, second, ..] if style == ToneStyle::New && …` keeps the
  rule table as one `match`; old style simply never takes that arm.
- **`str::split_once('=')`**: returns `Option<(&str, &str)>`, both halves borrowed from the
  argument, no allocation.
- **A closure that borrows mutably** (`let mut value = || … args.next() …`): it captures `args`
  by mutable reference, so it must be declared `mut`, and `args` can't be used elsewhere while
  the closure is alive.
- **`Option::as_deref`**: turns `Option<String>` into `Option<&str>`, so `parse_tone_style(&str)`
  can be passed straight to `and_then`.
