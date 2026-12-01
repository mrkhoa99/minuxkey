# Roadmap

Small, independently demonstrable features, delivered in order (see the constitution's
"Small features first" rule). Each one goes through the full Spec Kit flow in
`specs/NNN-name/`. Later items will be refined as we learn.

| # | Feature | Demo when done | Status |
|---|---|---|---|
| 001 | Telex letter marks: `aa→â`, `aw→ă`, `ee→ê`, `oo→ô`, `ow→ơ`, `uw→ư`, `dd→đ`, plus `uow→ươ` (adjacent keys only) | `cargo test` + CLI: type a word, see the result | ✅ done |
| 002 | Telex tone marks (`s f r x j`, `z` to remove) on a single syllable, new-style placement | CLI: `tieengs → tiếng` | ✅ done |
| 003 | Backspace & undo within a word; double key to cancel (`ss → s`) | CLI | ⏳ next |
| 004 | Restore raw keys for non-Vietnamese words (`text`, `class`) | CLI | |
| 004b | Free mark placement (Telex): `w`/repeated vowel/`d` modifies a matching letter anywhere earlier in the word (`dduong`+`w` → `đương`, `did` → `đi`) | CLI | |
| 005 | VNI input method | CLI with `--method vni` | |
| 006 | Old-style tone placement option (`hòa` vs `hoà`) | CLI flag | |
| 007 | macOS frontend (InputMethodKit), Telex only, on/off toggle | Type Vietnamese in TextEdit | |
| 008 | Windows frontend (TSF) | Type in Notepad | |
| 009 | Linux frontend (IBus or Fcitx5) | Type in gedit | |
| 010 | Settings: method, tone style, shortcut, tone target when vowels are split by consonants (first group / last group / plain letter; default first, from 002 clarification) | Settings UI / config file | |
| — | CI on 3 OSes, packaging & installers | Release artifacts | |
