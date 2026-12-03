//! Creates MinuxKey's COM object in this process, the way an app does when the user picks the
//! keyboard. Exits 0 if it worked, 1 if not, 2 when not on Windows. Used by CI's installer test
//! (specs/013-windows-installer, contracts/release.md):
//!
//! ```text
//! load-tip.exe        # built for x86_64, i686 or aarch64: tests that architecture's DLL
//! ```
//!
//! It proves Windows finds the registered DLL and that the DLL loads in a process of this
//! architecture: on an Arm64 PC, through the Arm64X forwarder (research R2).

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    let arch = std::env::consts::ARCH;
    match minuxkey::tsf::register::create_object() {
        Ok(()) => {
            println!("load-tip ({arch}): MinuxKey loaded");
            std::process::ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("load-tip ({arch}): MinuxKey did not load: {err}");
            std::process::ExitCode::from(1)
        }
    }
}

#[cfg(not(windows))]
fn main() -> std::process::ExitCode {
    eprintln!("load-tip runs on Windows only.");
    std::process::ExitCode::from(2)
}
