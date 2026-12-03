//! Prints whether MinuxKey's keyboard profile is registered for Vietnamese, and exits 0 if it is,
//! 1 if not, 2 on error. Used by CI's registration smoke test (research R12) and quickstart W7:
//!
//! ```text
//! regsvr32 /s minuxkey.dll   &&  cargo run -p minuxkey-windows --example check-profile
//! ```

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    match minuxkey::tsf::register::is_registered() {
        Ok(true) => {
            println!("MinuxKey profile: registered");
            std::process::ExitCode::SUCCESS
        }
        Ok(false) => {
            println!("MinuxKey profile: not registered");
            std::process::ExitCode::from(1)
        }
        Err(err) => {
            eprintln!("check-profile: {err}");
            std::process::ExitCode::from(2)
        }
    }
}

#[cfg(not(windows))]
fn main() -> std::process::ExitCode {
    eprintln!("check-profile runs on Windows only.");
    std::process::ExitCode::FAILURE
}
