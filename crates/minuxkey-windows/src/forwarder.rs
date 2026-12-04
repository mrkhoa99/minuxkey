//! Which file Windows should load MinuxKey from, on Arm64 PCs too (specs/013-windows-installer,
//! research R2). Pure Rust, compiled and tested on every OS.
//!
//! On an Arm64 PC the installer puts three files in one folder:
//! - `minuxkey.dll`: an *Arm64X pure forwarder*, with no code of its own. In an Arm64 app it
//!   forwards every call to `minuxkey_arm64.dll`; in an x64 app (run through emulation), to
//!   `minuxkey_x64.dll`.
//! - `minuxkey_arm64.dll` and `minuxkey_x64.dll`: the real MinuxKey, built for each.
//!
//! Registering goes through the forwarder too, so the code that runs is `minuxkey_arm64.dll`'s,
//! and its own path is `…\minuxkey_arm64.dll`. Registering *that* path would break x64 apps, which
//! can't load an Arm64 DLL. So the registered path must be the forwarder's.

/// The real DLL names the forwarder forwards to.
const FORWARDED_NAMES: [&str; 2] = ["minuxkey_arm64.dll", "minuxkey_x64.dll"];
/// The forwarder's name, the same as MinuxKey's DLL on x64 PCs.
const FORWARDER_NAME: &str = "minuxkey.dll";

/// The path to register as MinuxKey's `InprocServer32`, given the path of the DLL that is running
/// (`module`) and a way to check whether a file exists.
///
/// Returns the `minuxkey.dll` next to `module` when `module` is one of the forwarded DLLs and that
/// forwarder exists; otherwise `module` itself (x64 and x86 installs, developer builds).
///
/// `exists` is a parameter, not a call to the file system, so tests can say which files exist.
/// `impl Fn(&str) -> bool` accepts any function or closure with that shape.
pub fn inproc_server_path(module: &str, exists: impl Fn(&str) -> bool) -> String {
    // Windows paths use `\`; accept `/` too. `rfind` finds the last one; the file name follows.
    let name_start = module.rfind(['\\', '/']).map_or(0, |i| i + 1);
    let (folder, name) = module.split_at(name_start);
    // Windows file names are case-insensitive: `MinuxKey_ARM64.dll` is the same file.
    let forwarded = FORWARDED_NAMES
        .iter()
        .any(|forwarded| name.eq_ignore_ascii_case(forwarded));
    if forwarded {
        let forwarder = format!("{folder}{FORWARDER_NAME}");
        if exists(&forwarder) {
            return forwarder;
        }
    }
    module.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ARM64_FOLDER: &str = r"C:\Program Files\MinuxKey\arm64\";

    /// A file system where only the given files exist. The lifetime `'a` says the returned
    /// closure borrows `files`, so it can't outlive them (each test uses it within one statement).
    fn only<'a>(files: &'a [&'a str]) -> impl Fn(&str) -> bool + 'a {
        move |path| files.contains(&path)
    }

    #[test]
    fn an_x64_install_registers_its_own_dll() {
        let module = r"C:\Program Files\MinuxKey\x64\minuxkey.dll";
        assert_eq!(inproc_server_path(module, only(&[module])), module);
    }

    #[test]
    fn the_arm64_dll_registers_the_forwarder_beside_it() {
        let module = format!("{ARM64_FOLDER}minuxkey_arm64.dll");
        let forwarder = r"C:\Program Files\MinuxKey\arm64\minuxkey.dll";
        assert_eq!(inproc_server_path(&module, only(&[forwarder])), forwarder);
    }

    #[test]
    fn the_x64_dll_on_arm64_registers_the_forwarder_too() {
        let module = format!("{ARM64_FOLDER}minuxkey_x64.dll");
        let forwarder = r"C:\Program Files\MinuxKey\arm64\minuxkey.dll";
        assert_eq!(inproc_server_path(&module, only(&[forwarder])), forwarder);
    }

    #[test]
    fn without_a_forwarder_the_dll_registers_itself() {
        let module = format!("{ARM64_FOLDER}minuxkey_arm64.dll");
        assert_eq!(inproc_server_path(&module, only(&[])), module);
    }

    #[test]
    fn names_are_compared_without_case() {
        let module = r"C:\MK\MinuxKey_ARM64.DLL";
        assert_eq!(
            inproc_server_path(module, only(&[r"C:\MK\minuxkey.dll"])),
            r"C:\MK\minuxkey.dll"
        );
    }

    #[test]
    fn other_names_are_left_alone() {
        let module = r"C:\MK\minuxkey_arm64.dll.20261203.old";
        assert_eq!(
            inproc_server_path(module, only(&[r"C:\MK\minuxkey.dll"])),
            module
        );
    }

    #[test]
    fn a_bare_file_name_works() {
        assert_eq!(
            inproc_server_path("minuxkey_x64.dll", only(&["minuxkey.dll"])),
            "minuxkey.dll"
        );
    }
}
