//! `ibus-engine-minuxkey`: the program ibus-daemon starts (contracts/ibus-dbus.md "Process").

#[cfg(not(target_os = "linux"))]
fn main() -> std::process::ExitCode {
    eprintln!("MinuxKey's IBus engine runs only on Linux.");
    std::process::ExitCode::FAILURE
}

#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    std::process::ExitCode::SUCCESS
}
