# Quickstart: validating the engine options

## Automated

```sh
cargo test --workspace            # options_table.rs, unit tests, properties, frontend settings
cargo bench -p minuxkey-core      # process_key stays < 1 ms with every option (SC-005)
cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check
```

CLI demo (contracts/cli.md):

```sh
cargo run -q -p minuxkey-cli -- --placement strict <<< 'dduongw did xuaw dduowngf'
# dduongw did xuaw đường
cargo run -q -p minuxkey-cli -- --no-restore --split-tone last <<< 'minus hotels bansi'
# minú hotél baní
cargo run -q -p minuxkey-cli -- --no-restore --split-tone plain <<< 'minus hotels bansi'
# minus hotels bansi
cargo run -q -p minuxkey-cli <<< 'dduongw text minus'
# đương text minus          (defaults: unchanged)
```

## By hand (macOS)

Install the build (`scripts/macos/install.sh`, or the package from CI), then in TextEdit:

| # | Do | Expect |
|---|---|---|
| S1 | Menu-bar icon → Settings… | the window shows the five choices with today's values (defaults: Telex, New, Restore on, Free, First group) |
| S2 | Uncheck Restore; type `text ` | `tẽt ` |
| S3 | Choose Strict; type `dduongw ` then `dduowngf ` (Restore still off) | `đuongw ` (the `w` is a plain letter), `đường ` |
| S4 | (Restore off) choose Last group; type `minus ` | `minú ` |
| S5 | Choose Tone key as a letter; type `bansi ` | `bansi ` |
| S6 | Quit MinuxKey (or log out and in); open Settings | the choices from S2–S5 are kept |
| S7 | `defaults read io.github.mrkhoa99.inputmethod.MinuxKey` | only the six keys of the contract |
| S8 | Restore everything to the defaults; type `dduongw text minus ` | `đương text minus ` |

Record the results in `docs/macos/manual-test.md`.
