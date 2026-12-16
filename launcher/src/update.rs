//! AURIX RX's own updates, from the GitHub releases of the repository named in `update.txt`
//! (one line, `owner/name`) beside the launcher. Without that file nothing is checked.
//!
//! A release carries `AURIX-RX-update.zip`: the launcher, `bin\aurix.exe` and what ships with
//! them, never the player's `launcher.ini`, saves or the game's settings. Installing renames the
//! running launcher to `.old` (Windows lets a running exe be renamed, not written), unpacks the
//! zip over the folder and starts the new launcher; the `.old` is removed at its next start.

use std::path::{Path, PathBuf};

use crate::paths::{LAUNCHER_EXE, Root};

/// The asset every release carries.
pub const ASSET: &str = "AURIX-RX-update.zip";

/// `v1.2.3` / `1.2.3` as numbers.
pub fn version_of(text: &str) -> Option<(u32, u32, u32)> {
    let t = text.trim().trim_start_matches('v');
    let mut p = t.split('.');
    let a = p.next()?.parse().ok()?;
    let b = p.next()?.parse().ok()?;
    let c = p.next()?.split('-').next()?.parse().ok()?;
    p.next().is_none().then_some((a, b, c))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: (u32, u32, u32),
    pub tag: String,
    pub repo: String,
}

impl Release {
    pub fn version_text(&self) -> String {
        format!("{}.{}.{}", self.version.0, self.version.1, self.version.2)
    }
    pub fn asset_url(&self) -> String {
        format!("https://github.com/{}/releases/download/{}/{ASSET}", self.repo, self.tag)
    }
}

/// The repository of `update.txt` beside the launcher, if it names one.
pub fn repo(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join("update.txt")).ok()?;
    let line = text.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('#'))?;
    let line = line.trim_start_matches("https://github.com/").trim_end_matches('/');
    let mut parts = line.split('/');
    let (owner, name) = (parts.next()?, parts.next()?);
    let ok = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    (ok(owner) && ok(name) && parts.next().is_none()).then(|| format!("{owner}/{name}"))
}

/// The newest release of `repo` (its latest, not a pre-release).
pub fn latest(repo: &str) -> anyhow::Result<Option<Release>> {
    let tag = match larp_net::location(&format!("https://github.com/{repo}/releases/latest")) {
        Ok(to) => to.trim_end_matches('/').rsplit('/').next().unwrap_or_default().to_owned(),
        Err(e) => {
            let json = larp_net::text(&format!("https://api.github.com/repos/{repo}/releases/latest")).map_err(|_| e)?;
            tag_in_json(&json).unwrap_or_default()
        }
    };
    Ok(version_of(&tag).map(|version| Release { version, tag, repo: repo.to_owned() }))
}

fn tag_in_json(json: &str) -> Option<String> {
    let at = json.find("\"tag_name\"")? + "\"tag_name\"".len();
    let rest = json[at..].trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    Some(rest[..rest.find('"')?].to_owned())
}

pub type Progress = std::sync::Arc<std::sync::Mutex<String>>;

/// The release downloaded and unpacked over `dir` (the game closed). Returns the lines to show.
pub fn install(dir: &Path, rel: &Release, progress: &Progress) -> anyhow::Result<Vec<String>> {
    use anyhow::Context;
    let work = dir.join("_update");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work)?;
    let zip = work.join(ASSET);
    larp_net::download(&rel.asset_url(), &zip, |done, total| {
        let mb = |b: u64| b as f64 / 1_048_576.0;
        let text = match total {
            Some(t) if t > 0 => format!("{:.1} / {:.1} MB", mb(done), mb(t)),
            _ => format!("{:.1} MB", mb(done)),
        };
        if let Ok(mut p) = progress.lock() {
            *p = text;
        }
    })
    .with_context(|| format!("download {}", rel.asset_url()))?;
    // The zip is checked whole before anything in the folder changes.
    let check = work.join("check");
    larp_net::unzip(&zip, &check, &[]).context("the zip could not be read")?;
    if !check.join(LAUNCHER_EXE).is_file() {
        anyhow::bail!("{ASSET} has no {LAUNCHER_EXE}");
    }
    let me = dir.join(LAUNCHER_EXE);
    let old = old_path(&me);
    let _ = std::fs::remove_file(&old);
    std::fs::rename(&me, &old).context("the launcher could not be set aside")?;
    if let Err(e) = larp_net::unzip(&zip, dir, &[]) {
        let _ = std::fs::rename(&old, &me);
        return Err(e).context("unpack (is the game still open?)");
    }
    let _ = std::fs::remove_dir_all(&work);
    Ok(vec![format!("AURIX RX v{}", rel.version_text())])
}

pub fn old_path(exe: &Path) -> PathBuf {
    let mut s = exe.as_os_str().to_owned();
    s.push(".old");
    PathBuf::from(s)
}

/// What an update or the base's scripts left behind.
pub fn tidy(root: &Root) {
    let me = root.dir.join(LAUNCHER_EXE);
    let _ = std::fs::remove_file(old_path(&me));
    let _ = std::fs::remove_dir_all(root.dir.join("_update"));
    if root.packaged && me.is_file() {
        for leftover in ["launcher.ps1", "install-deps.ps1", "install-deps.cmd"] {
            let _ = std::fs::remove_file(root.dir.join(leftover));
        }
        // 0.4.2: the game is `bin\aurix.exe`; the `larp.exe` an older version left beside it
        // goes (not while it runs: Windows keeps a running program's file).
        let bin = root.dir.join("bin");
        if bin.join(crate::paths::GAME_LAYER_EXE).is_file() {
            for old in [crate::paths::OLD_LAYER_EXE, "larp.pdb"] {
                let _ = std::fs::remove_file(bin.join(old));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_and_tags() {
        assert_eq!(version_of("v1.5.6"), Some((1, 5, 6)));
        assert_eq!(version_of("1.10.0"), Some((1, 10, 0)));
        assert_eq!(version_of("v0.3.0-beta"), Some((0, 3, 0)));
        assert_eq!(version_of("v2026.12.06.1"), None);
        let r = Release { version: (0, 3, 0), tag: "v0.3.0".into(), repo: "a/b".into() };
        assert_eq!(r.asset_url(), "https://github.com/a/b/releases/download/v0.3.0/AURIX-RX-update.zip");
        assert_eq!(tag_in_json(r#"{"url":"x","tag_name": "v1.5.6","name":"y"}"#).as_deref(), Some("v1.5.6"));
    }

    #[test]
    fn repo_file() {
        let d = std::env::temp_dir().join("aurix-repo-test");
        let _ = std::fs::create_dir_all(&d);
        std::fs::write(d.join("update.txt"), "# repo\nhttps://github.com/some-one/AURIX-RX/\n").unwrap();
        assert_eq!(repo(&d).as_deref(), Some("some-one/AURIX-RX"));
        std::fs::write(d.join("update.txt"), "bad repo name/x").unwrap();
        assert_eq!(repo(&d), None);
    }

    #[test]
    fn an_update_from_0_4_1_runs_aurix_exe_and_drops_larp_exe() {
        let d = std::env::temp_dir().join(format!("aurix-rename-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("bin")).unwrap();
        std::fs::write(d.join(LAUNCHER_EXE), b"launcher").unwrap();
        // 0.4.1's folder: only larp.exe, still the game.
        std::fs::write(d.join("bin").join("larp.exe"), b"old").unwrap();
        let root = Root::at(&d);
        assert!(root.packaged);
        assert!(root.layer.as_ref().unwrap().exe.ends_with("larp.exe"));
        tidy(&root);
        assert!(d.join("bin").join("larp.exe").is_file(), "kept while it is the only game");
        // The update put aurix.exe beside it: aurix.exe is the game, larp.exe goes.
        std::fs::write(d.join("bin").join("aurix.exe"), b"new").unwrap();
        let root = Root::at(&d);
        assert!(root.layer.as_ref().unwrap().exe.ends_with("aurix.exe"));
        tidy(&root);
        assert!(!d.join("bin").join("larp.exe").exists());
        assert!(d.join("bin").join("aurix.exe").is_file());
        assert!(crate::paths::is_game_name("AURIX.EXE") && crate::paths::is_game_name("larp.exe"));
        assert!(!crate::paths::is_game_name("AURIX Launcher.exe"));
        let _ = std::fs::remove_dir_all(&d);
    }
}
