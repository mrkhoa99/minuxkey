//! Build script: on Windows, compile the DLL's resources (the bamboo leaf and VI/EN icons, and the
//! version, research R9) into it.
//!
//! A build script runs on the machine doing the build, so it checks the *target* OS through
//! Cargo's `CARGO_CFG_TARGET_OS` variable rather than `cfg!(windows)` (which describes the build
//! machine).

fn main() {
    println!("cargo::rerun-if-changed=res");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    // The MSVC linker suggests marking COM's four entry points (`DllGetClassObject`, …) PRIVATE
    // (warning LNK4104): that only keeps them out of the import library, which nobody uses for
    // a COM DLL. Rust writes the export list itself, so we can't mark them; silence the advice.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo::rustc-cdylib-link-arg=/IGNORE:4104");
    }
    compile_resources();
}

/// Fills `res/minuxkey.rc.in` with the crate's version and the icons' full paths, writes it to
/// `OUT_DIR`, and has `embed-resource` compile and link it. Writing a filled-in copy avoids
/// passing quoted strings through the resource compiler's command line.
#[cfg(windows)]
fn compile_resources() {
    use std::{env, fs, path::PathBuf};

    let fail = |what: &str, err: &dyn std::fmt::Display| -> ! {
        panic!("minuxkey-windows build script: {what}: {err}")
    };
    let manifest_dir = PathBuf::from(
        env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|e| fail("CARGO_MANIFEST_DIR", &e)),
    );
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap_or_else(|e| fail("OUT_DIR", &e)));
    let version = env::var("CARGO_PKG_VERSION").unwrap_or_else(|e| fail("CARGO_PKG_VERSION", &e));

    // "0.1.0" → "0,1,0,0", the four numbers a VERSIONINFO block wants.
    let mut numbers: Vec<String> = version.split('.').map(str::to_owned).collect();
    numbers.resize(4, "0".to_owned());
    let res = manifest_dir.join("res");
    // The resource compiler wants backslashes doubled inside quoted paths.
    let path_of = |name: &str| res.join(name).display().to_string().replace('\\', "\\\\");

    let template = fs::read_to_string(res.join("minuxkey.rc.in"))
        .unwrap_or_else(|e| fail("reading res/minuxkey.rc.in", &e));
    let rc = template
        .replace("@VERSION_COMMA@", &numbers.join(","))
        .replace("@VERSION@", &version)
        .replace("@LEAF_ICO@", &path_of("leaf.ico"))
        .replace("@VI_ICO@", &path_of("vi.ico"))
        .replace("@EN_ICO@", &path_of("en.ico"));
    let rc_path = out_dir.join("minuxkey.rc");
    fs::write(&rc_path, rc).unwrap_or_else(|e| fail("writing minuxkey.rc", &e));

    embed_resource::compile(&rc_path, embed_resource::NONE)
        .manifest_optional()
        .unwrap_or_else(|e| fail("compiling minuxkey.rc", &e));
}

/// Cross-checking a Windows target from another OS (`cargo check --target …-windows-msvc`) has no
/// resource compiler; the resources only matter in a real Windows build.
#[cfg(not(windows))]
fn compile_resources() {}
