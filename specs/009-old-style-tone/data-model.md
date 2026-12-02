# Data Model: Old-Style Tone Placement Option

## New public type

| Type | Values | Default | Where |
|---|---|---|---|
| `ToneStyle` | `New` (`hoà`), `Old` (`hòa`) | `New` | `Config::tone_style` |

`Config { restore: bool, method: InputMethod, tone_style: ToneStyle }`. `Engine` unchanged.

## Placement rules (002) by style

| Rule | New style | Old style |
|---|---|---|
| 1. `qu`/`gi` skip their `u`/`i` | same | same |
| 2. a marked vowel takes the tone (last one) | same | same |
| 3. one vowel | same | same |
| 4. `oa` `oe` `uy` first in the group → **second** vowel | yes | **no** (falls through) |
| 5. vowels + final consonant → last vowel | same | same |
| 6. open: first of two, middle of three | same | same |

## Walkthrough (old style)

| Keys | Vowel group | Rule | Result |
|---|---|---|---|
| `hoaf` | `oa`, open | 6 (first of two) | `hòa` |
| `hoanf` | `oa` + `n` | 5 (last) | `hoàn` |
| `thuyr` | `uy`, open | 6 | `thủy` |
| `ngoaif` | `oai`, open | 6 (middle) | `ngoài` |
| `khuyur` | `uyu`, open | 6 (middle) | `khuỷu` |
| `quys` | `y` (rule 1) | 3 | `quý` |
| `hoaf` + `n` | `oa` → `oa` + `n` | 6 → 5 | `hòa` → `hoàn` |
