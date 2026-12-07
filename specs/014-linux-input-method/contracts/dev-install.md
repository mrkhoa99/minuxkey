# Contract: Linux developer install

## `scripts/linux/dev-install.sh`

```text
scripts/linux/dev-install.sh               build (release) and install
scripts/linux/dev-install.sh --uninstall   remove the program and the component file
scripts/linux/dev-install.sh --uninstall --purge   … and the settings file
```

- Runs as the normal user; uses `sudo` only for the two copies/removals below (asks once).
- Fails early, with a message saying what to install, if `cargo` or `ibus` is missing.
- Install steps:
  1. `cargo build --release -p minuxkey-linux` (as the user, never under `sudo`);
  2. install the program to `/usr/local/lib/minuxkey/ibus-engine-minuxkey` (0755);
  3. generate `/usr/share/ibus/component/minuxkey.xml` from
     `crates/minuxkey-linux/data/minuxkey.xml.in` (program path, version) (0644);
  4. `ibus write-cache`, then `ibus restart`;
  5. print the next step: *Settings → Keyboard → Add Input Source → Vietnamese → MinuxKey*
     (or log out and in if it isn't listed yet).
- Running it again replaces the program; settings are kept (US4 scenario 2).
- Uninstall: removes both files (and `/usr/local/lib/minuxkey/` if empty), `ibus write-cache`,
  `ibus restart`; with `--purge` also removes `~/.config/minuxkey/`. It does not edit the user's
  input sources; GNOME drops a source whose engine is gone.

## Component file (`minuxkey.xml.in`)

```xml
<?xml version="1.0" encoding="utf-8"?>
<component>
  <name>org.freedesktop.IBus.MinuxKey</name>
  <description>MinuxKey Vietnamese input method</description>
  <exec>@EXEC@ --ibus</exec>
  <version>@VERSION@</version>
  <author>Khoa Dinh Truong</author>
  <license>MIT OR Apache-2.0</license>
  <homepage>https://github.com/mrkhoa99/minuxkey</homepage>
  <textdomain>minuxkey</textdomain>
  <engines>
    <engine>
      <name>minuxkey</name>
      <language>vi</language>
      <license>MIT OR Apache-2.0</license>
      <author>Khoa Dinh Truong</author>
      <layout>us</layout>
      <longname>MinuxKey</longname>
      <description>Vietnamese: Telex and VNI</description>
      <rank>0</rank>
      <symbol>VI</symbol>
    </engine>
  </engines>
</component>
```

The 015 package will install the same file with a packaged `@EXEC@` path.

## With the 015 package

The package installs this component with `@EXEC@ = /usr/libexec/ibus-engine-minuxkey`
([015 contracts/package.md](../../015-linux-package/contracts/package.md)). The script therefore:
refuses to install while `dpkg-query -W -f='${Status}' minuxkey` reports `install ok installed`
("MinuxKey's package is installed; remove it first: sudo apt remove minuxkey"), before building
anything; and on `--uninstall`, when `dpkg -S /usr/share/ibus/component/minuxkey.xml` names the
`minuxkey` package, removes only `/usr/local/lib/minuxkey/` (and with `--purge` the settings),
says the packaged MinuxKey stays, and leaves the component alone.
