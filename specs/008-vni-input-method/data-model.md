# Data Model: VNI Input Method

## New public type

| Type | Values | Default | Where |
|---|---|---|---|
| `InputMethod` | `Telex`, `Vni` | `Telex` | `Config::method` |

`Config { restore: bool, method: InputMethod }`. `Engine` fields are unchanged.

## Key meanings (research R1, R2)

| Key | Telex | VNI |
|---|---|---|
| `a`–`z` | letter, mark key (`a e o w d`) or tone key (`s f r x j z`) | always a plain letter |
| `0`–`9` | ends the word (as today) | word key: see below |

| VNI key | Meaning | When it can't apply |
|---|---|---|
| `1` `2` `3` `4` `5` | tone sắc, huyền, hỏi, ngã, nặng (replaces the current one) | no vowel → plain digit |
| `0` | remove the tone | no tone → plain digit |
| `6` | circumflex on `a`/`e`/`o` | no target → plain digit |
| `7` | horn on `o`/`u` (both for `uo`) | no target → plain digit |
| `8` | breve on `a` | no target → plain digit |
| `9` | stroke on `d` (adjacent or the word's first letter) | no target → plain digit |

## Mark actions (`marks.rs`, R2)

| Action | Candidates (as in 007: adjacent first, then the vowel group last to first) |
|---|---|
| `Circumflex(Some(v))` | adjacent `v`; then `v` in the group, only if `free_circumflex` |
| `Circumflex(None)` | adjacent `a`/`e`/`o`; then `a`/`e`/`o` in the group, only if `free_circumflex` |
| `HornOrBreve` | adjacent `uo` pair / `a` / `o` / `u`; then the `uo` pair, `a`/`o`/`u` in the group |
| `Horn` | adjacent `uo` pair / `o` / `u`; then the `uo` pair, `o`/`u` in the group |
| `Breve` | adjacent `a`; then `a` in the group |
| `Stroke` | adjacent `d`; then letter 0 if `d` |

`free_circumflex`: Telex → the word has no tone yet (007); VNI → always (R4).
Choice, cancel and fallback are 007's, unchanged.

## Engine flow for a word key

```text
key is a word key? (Telex: ASCII letter; VNI: ASCII letter or digit)  no → end the word
record key in `keys`
mode Normal:
    method.mark_action(key) → Applied | Cancelled (push key, Literal) | NotMark
    method.tone_key(key)    → set / cancel (push key, Literal) / remove, if the word has a vowel
    otherwise push key as a plain character; a plain digit makes the word Digit (R3)
    normalize_uo_horn; restore_if_hopeless (004)
mode Cancelled / Restored / Digit: push key
Backspace in mode Digit: when no plain digit is left, back to Normal
```

`Literal` above is `Mode::Cancelled` (003). `Digit` is new in 008 (research R3).

## Rebuilt keys after Backspace (R5)

| Letter / tone | Telex | VNI |
|---|---|---|
| `â ê ô` | `aa ee oo` | `a6 e6 o6` |
| `ă` | `aw` | `a8` |
| `ơ ư` | `ow uw` | `o7 u7` |
| `đ` | `dd` | `d9` |
| tone, at the end | `s f r x j` | `1 2 3 4 5` |

## Walkthrough (VNI)

| Keys | After each key | Commit |
|---|---|---|
| `tieng61` | `t`, `ti`, `tie`, `tien`, `tieng`, `tiêng`, `tiếng` | `tiếng` |
| `d9uong7` | `d`, `đ`, `đu`, `đuo`, `đuon`, `đuong`, `đương` | `đương` |
| `thuo73` | … `thuo`, `thuơ` (nothing after `o`), `thuở` | `thuở` |
| `a11` | `a`, `á`, `a1` (cancel → `Cancelled`) | `a1` |
| `h2o2` | `h`, `h2` (no vowel → `Digit`), `h2o`, `h2o2` | `h2o2` |
| `covid19` | `c`, `co`, `cov` → restored, `covi`, `covid`, `covid1`, `covid19` | `covid19` |
| `toi10` | `t`, `to`, `toi`, `tói`, `toi` | `toi` |
