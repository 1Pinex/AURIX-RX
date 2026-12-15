//! The AURIX Launcher's Windows resources: its icon (`assets/aurix.ico`, the orb of the window's
//! mark) and its version information (AURIX's own version, from this crate's `Cargo.toml`, and
//! the base's, from the root's `VERSION`), compiled by the Windows SDK's `rc.exe` and linked
//! into the executable. Without `rc.exe` the launcher is built with neither (a warning says so).
//!
//! Derived from LumeGX-RDNA1's `apps/larp-launcher/build.rs` (GPL-3.0-or-later).

use std::path::{Path, PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/aurix.ico");
    println!("cargo:rerun-if-changed=../../VERSION");
    println!("cargo:rerun-if-env-changed=RC_EXE");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let Some(rc) = find_rc() else {
        println!("cargo:warning=aurix-launcher: no rc.exe (the Windows SDK's; RC_EXE names one): the launcher has no icon");
        return;
    };
    let manifest = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    let base = std::fs::read_to_string(manifest.join("..").join("..").join("VERSION"))
        .ok()
        .and_then(|t| t.lines().next().map(|l| l.trim().to_owned()))
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "0.0.0".to_owned());
    let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".to_owned());
    let nums: Vec<u32> = version.split(['.', '-']).filter_map(|p| p.parse().ok()).chain(std::iter::repeat(0)).take(4).collect();
    let icon = manifest.join("assets").join("aurix.ico");
    let quoted = |p: &Path| p.display().to_string().replace('\\', "\\\\");
    let script = format!(
        "1 ICON \"{icon}\"\r\n\
         1 VERSIONINFO\r\n\
         FILEVERSION {a},{b},{c},{d}\r\n\
         PRODUCTVERSION {a},{b},{c},{d}\r\n\
         FILEOS 0x40004\r\n\
         FILETYPE 0x1\r\n\
         BEGIN\r\n\
         \x20 BLOCK \"StringFileInfo\"\r\n\
         \x20 BEGIN\r\n\
         \x20   BLOCK \"040904B0\"\r\n\
         \x20   BEGIN\r\n\
         \x20     VALUE \"CompanyName\", \"AURIX\"\r\n\
         \x20     VALUE \"FileDescription\", \"AURIX Launcher\"\r\n\
         \x20     VALUE \"ProductName\", \"AURIX RX 5700 XT\"\r\n\
         \x20     VALUE \"FileVersion\", \"{version}\"\r\n\
         \x20     VALUE \"ProductVersion\", \"{version}\"\r\n\
         \x20     VALUE \"OriginalFilename\", \"AURIX Launcher.exe\"\r\n\
         \x20     VALUE \"LegalCopyright\", \"GPL-3.0-or-later. Based on LumeGX-RDNA1 {base}\"\r\n\
         \x20   END\r\n\
         \x20 END\r\n\
         \x20 BLOCK \"VarFileInfo\"\r\n\
         \x20 BEGIN\r\n\
         \x20   VALUE \"Translation\", 0x409, 1200\r\n\
         \x20 END\r\n\
         END\r\n",
        icon = quoted(&icon),
        a = nums[0],
        b = nums[1],
        c = nums[2],
        d = nums[3],
    );
    let rc_file = out.join("launcher.rc");
    let res_file = out.join("launcher.res");
    std::fs::write(&rc_file, script).expect("launcher.rc");
    let status = std::process::Command::new(&rc)
        .arg("/nologo")
        .arg("/fo")
        .arg(&res_file)
        .arg(&rc_file)
        .status();
    match status {
        Ok(s) if s.success() => println!("cargo:rustc-link-arg-bins={}", res_file.display()),
        other => println!("cargo:warning=aurix-launcher: rc.exe failed ({other:?}): the launcher has no icon"),
    }
}

/// `RC_EXE`, else the newest Windows 10/11 SDK's x64 `rc.exe`.
fn find_rc() -> Option<PathBuf> {
    if let Some(rc) = std::env::var_os("RC_EXE").map(PathBuf::from).filter(|p| p.is_file()) {
        return Some(rc);
    }
    let kits = PathBuf::from(std::env::var_os("ProgramFiles(x86)").unwrap_or_else(|| "C:\\Program Files (x86)".into()))
        .join("Windows Kits")
        .join("10")
        .join("bin");
    let mut versions: Vec<PathBuf> = std::fs::read_dir(&kits)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.join("x64").join("rc.exe").is_file())
        .collect();
    versions.sort();
    versions.pop().map(|v| v.join("x64").join("rc.exe"))
}
