//! What "About MinuxKey…" shows, the same on every OS: name, version, author, license and where
//! the project lives. Each frontend shows it its own way (macOS: an alert; Windows: a message box).

/// The version every frontend shows (the workspace version, from `Cargo.toml`).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Who made MinuxKey.
pub const AUTHOR: &str = "Khoa Dinh Truong";
/// The license, as in `Cargo.toml`.
pub const LICENSE: &str = "MIT OR Apache-2.0";
/// Where the source, releases and issues are.
pub const PROJECT_URL: &str = "https://github.com/mrkhoa99/minuxkey";

/// The About box's title: `MinuxKey 0.1.0`.
pub fn title() -> String {
    format!("MinuxKey {VERSION}")
}

/// The About box's text, one item per line.
pub fn details() -> String {
    format!(
        "Vietnamese input method (Telex and VNI).\n\nMade by {AUTHOR}\nLicense: {LICENSE}\n{PROJECT_URL}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_shows_the_workspace_version() {
        assert_eq!(title(), format!("MinuxKey {}", env!("CARGO_PKG_VERSION")));
    }

    #[test]
    fn details_name_the_author_license_and_project() {
        let text = details();
        assert!(text.contains("Made by Khoa Dinh Truong"));
        assert!(text.contains("MIT OR Apache-2.0"));
        assert!(text.contains("https://github.com/mrkhoa99/minuxkey"));
    }
}
