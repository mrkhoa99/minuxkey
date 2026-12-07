# Quickstart: validating the AppStream description

## Automated (every pull request and release)

CI job `linux (package, …)` (contracts/metainfo.md): the package lists the description and the
icon; in an Ubuntu 26.04 container the installed description passes `appstreamcli validate
--strict --no-net` and the system catalog returns MinuxKey with the expected fields
(`scripts/linux/check-metainfo.sh`). All 015 checks keep running.

Locally on a Mac (OrbStack/Docker), with a package built as in 015's quickstart:

```sh
docker run --rm -v "$PWD":/src -w /src ubuntu:26.04 bash -c '
  apt-get update -qq && apt-get install -y -qq ./target/minuxkey_*.deb appstream
  scripts/linux/check-metainfo.sh "$(sed -n "s/^version = \"\(.*\)\"/\1/p" Cargo.toml | head -1)"'
```

**Broken on purpose (SC-003)**, once while implementing: remove `<project_license>` from the
template, rebuild, run the above: it must fail (the validator alone wouldn't, research R6).
Then remove `<summary>`: the validator fails. Restore the file.

## By hand (device test, Ubuntu 26.04 VM)

| # | Do | Expect |
|---|---|---|
| M1 | Install the package built from this branch (`sudo apt install ./minuxkey_…deb`), then `appstreamcli get --details io.github.mrkhoa99.minuxkey` | Name MinuxKey, summary, developer, license MIT OR Apache-2.0, homepage, icon |
| M2 | Close and reopen App Center; search "MinuxKey", then "Vietnamese" | Best effort (SC-005): MinuxKey listed with its name and leaf icon. If not, note what is shown; 019 takes it up |
| M3 | Open the downloaded `.deb` in App Center | As in 015: "Potentially unsafe", "License unknown" (expected, research R1); the release notes explain both |

Record the results in `docs/linux/manual-test.md`.
