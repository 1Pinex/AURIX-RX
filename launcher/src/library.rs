//! What the pages Saves, Mods and Logs and PLAY's menu show (AURIX 0.4.6): the shaders already
//! prepared, the game's saves and their copies, the mods in the `mods` folder, the newest lines of
//! the run's log.

use std::path::{Path, PathBuf};

use crate::paths::Layer;

// ---- the shaders ----

/// The pipelines already compiled and kept for the next run, and the last preparation a log
/// tells of.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shaders {
    /// Pipelines kept on disk, and their bytes.
    pub pipelines: u64,
    pub bytes: u64,
    /// Whether the list of the game's pipelines from earlier runs is there: without it a first
    /// preparation only makes those of the start.
    pub listed: bool,
    /// The last preparation: pipelines made and the milliseconds the game was held.
    pub last: Option<(u64, u64)>,
    /// Whether that is the newest run's (`play.log`).
    pub last_newest: bool,
}

/// The kept pipelines (`cache\pipelines\blobs*\<xx>\<rest>`), the list, and the last
/// preparation of `play.log`, else of `play-previous.log`.
pub fn shaders(layer: &Layer) -> Shaders {
    let dir = layer.home.join("cache").join("pipelines");
    let mut out = Shaders { listed: dir.join("created-pipelines.bin").is_file(), ..Default::default() };
    if let Ok(top) = std::fs::read_dir(&dir) {
        for blobs in top.flatten().filter(|e| e.file_name().to_string_lossy().starts_with("blobs")) {
            for sub in std::fs::read_dir(blobs.path()).into_iter().flatten().flatten() {
                for file in std::fs::read_dir(sub.path()).into_iter().flatten().flatten() {
                    if let Ok(m) = file.metadata()
                        && m.is_file()
                    {
                        out.pipelines += 1;
                        out.bytes += m.len();
                    }
                }
            }
        }
    }
    let logs = layer.home.join("logs");
    let of = |f: &str| std::fs::read(logs.join(f)).ok().and_then(|b| last_preparation(&String::from_utf8_lossy(&b)));
    out.last = of("play.log");
    out.last_newest = out.last.is_some();
    if out.last.is_none() {
        out.last = of("play-previous.log");
    }
    out
}

/// The last line of a log that ends a preparation, as its `made` and `held_ms`.
fn last_preparation(text: &str) -> Option<(u64, u64)> {
    let ends = ["every queued one is made", "those drawn and dispatched before are made"];
    let line = text.lines().rev().find(|l| l.contains("pipelines:") && ends.iter().any(|e| l.contains(e)))?;
    let field = |name: &str| -> Option<u64> {
        let at = line.find(&format!(" {name}="))? + name.len() + 2;
        line[at..].chars().take_while(char::is_ascii_digit).collect::<String>().parse().ok()
    };
    Some((field("made")?, field("held_ms").unwrap_or(0)))
}

// ---- the saves ----

/// The game's saves folder (`data\<title id>\saves`), where its id is known.
pub fn saves_dir(layer: &Layer, title: Option<&str>) -> Option<PathBuf> {
    Some(layer.home.join("data").join(title?).join("saves"))
}

/// An entry of a folder: its name, bytes (a folder's, all it holds) and when it last changed
/// (Unix seconds).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub bytes: u64,
    pub changed: i64,
}

/// The entries of `dir`, the newest first.
pub fn entries(dir: &Path) -> Vec<Entry> {
    let mut out: Vec<Entry> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| {
            let p = e.path();
            let changed = e.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs() as i64);
            Entry { name: e.file_name().to_string_lossy().into_owned(), bytes: bytes_of(&p), changed }
        })
        .collect();
    out.sort_by(|a, b| b.changed.cmp(&a.changed).then_with(|| a.name.cmp(&b.name)));
    out
}

fn bytes_of(p: &Path) -> u64 {
    match std::fs::metadata(p) {
        Ok(m) if m.is_dir() => std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| bytes_of(&e.path())).sum(),
        Ok(m) => m.len(),
        Err(_) => 0,
    }
}

/// The folder the saves' copies go to.
pub fn backups_dir(layer: &Layer) -> PathBuf {
    layer.home.join("backups")
}

/// A copy of the saves folder, `backups\saves-<stamp>`, its path.
pub fn back_up(saves: &Path, backups: &Path, stamp: &str) -> std::io::Result<PathBuf> {
    if !saves.is_dir() {
        return Err(std::io::Error::new(std::io::ErrorKind::NotFound, "no saves yet"));
    }
    let to = backups.join(format!("saves-{stamp}"));
    copy_dir(saves, &to)?;
    Ok(to)
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)?.flatten() {
        let p = e.path();
        if p.is_dir() {
            copy_dir(&p, &to.join(e.file_name()))?;
        } else {
            std::fs::copy(&p, to.join(e.file_name()))?;
        }
    }
    Ok(())
}

// ---- the mods ----

/// The folder the game loads mods (`.dll`, `.asi`) from: `mods` in the install folder.
pub fn mods_dir(layer: &Layer) -> PathBuf {
    layer.home.join("mods")
}

/// A mod: its file, the name shown, and whether the game loads it (a mod turned off is the
/// same file with `.off` after its name, which the game passes over).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mod {
    pub path: PathBuf,
    pub name: String,
    pub on: bool,
}

/// What a file of the mods folder is: its name shown and whether it is on; `None` for a file
/// that is no mod.
fn mod_of(file: &str) -> Option<(String, bool)> {
    let lower = file.to_ascii_lowercase();
    let is_mod = |s: &str| s.ends_with(".dll") || s.ends_with(".asi");
    if is_mod(&lower) {
        return Some((file.to_owned(), true));
    }
    let base = lower.strip_suffix(".off")?;
    is_mod(base).then(|| (file[..base.len()].to_owned(), false))
}

/// The mods of `dir`, by name.
pub fn mods(dir: &Path) -> Vec<Mod> {
    let mut out: Vec<Mod> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_file())
        .filter_map(|e| {
            let (name, on) = mod_of(&e.file_name().to_string_lossy())?;
            Some(Mod { path: e.path(), name, on })
        })
        .collect();
    out.sort_by_key(|m| m.name.to_ascii_lowercase());
    out
}

/// Turns a mod on or off (renames its file), its new path.
pub fn switch(m: &Mod) -> std::io::Result<PathBuf> {
    let dir = m.path.parent().unwrap_or(Path::new("."));
    let to = if m.on { dir.join(format!("{}.off", m.name)) } else { dir.join(&m.name) };
    if to.exists() {
        return Err(std::io::Error::new(std::io::ErrorKind::AlreadyExists, "a file of that name is there"));
    }
    std::fs::rename(&m.path, &to)?;
    Ok(to)
}

// ---- the log ----

/// The last `max` bytes of `path`, from the first whole line in them.
pub fn tail(path: &Path, max: u64) -> Option<String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    let from = len.saturating_sub(max);
    f.seek(SeekFrom::Start(from)).ok()?;
    let mut bytes = Vec::with_capacity((len - from) as usize);
    f.read_to_end(&mut bytes).ok()?;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    Some(if from > 0 { text.split_once('\n').map_or(String::new(), |(_, rest)| rest.to_owned()) } else { text })
}

/// How bad a log line is: 2 an error, 1 a warning, 0 the rest.
pub fn level(line: &str) -> u8 {
    let word = |w: &str| line.split_whitespace().take(3).any(|t| t == w);
    if word("ERROR") || line.contains("panicked") {
        2
    } else if word("WARN") {
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("aurix-library-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn the_last_preparation_of_a_log() {
        let log = "2026 INFO aurix_gpu::pipeline::make: pipelines: every queued one is made, the title gets its input made=1200 held_ms=45000\n\
                   2026 INFO x: other\n\
                   2026 INFO aurix_gpu::pipeline::make: pipelines: those drawn and dispatched before are made, the title gets its input (AURIX_PIPELINE_HOLD=drawn) made=2210 held_ms=9100 made_in_the_background=90000\n";
        assert_eq!(last_preparation(log), Some((2210, 9100)));
        assert_eq!(last_preparation("pipelines: prepared, every queued one is made; the run ends made=5 held_ms=7"), Some((5, 7)));
        assert_eq!(last_preparation("nothing here"), None);
    }

    #[test]
    fn mods_are_turned_off_by_name() {
        assert_eq!(mod_of("Trainer.ASI"), Some(("Trainer.ASI".into(), true)));
        assert_eq!(mod_of("fix.dll.off"), Some(("fix.dll".into(), false)));
        assert_eq!(mod_of("readme.txt"), None);
        assert_eq!(mod_of("notes.off"), None);
        let d = scratch("mods");
        std::fs::write(d.join("a.dll"), b"x").unwrap();
        std::fs::write(d.join("b.asi.off"), b"x").unwrap();
        std::fs::write(d.join("c.ini"), b"x").unwrap();
        let list = mods(&d);
        assert_eq!(list.iter().map(|m| (m.name.as_str(), m.on)).collect::<Vec<_>>(), [("a.dll", true), ("b.asi", false)]);
        let off = switch(&list[0]).unwrap();
        assert_eq!(off, d.join("a.dll.off"));
        let on = switch(&list[1]).unwrap();
        assert_eq!(on, d.join("b.asi"));
        assert!(d.join("a.dll.off").is_file() && d.join("b.asi").is_file());
    }

    #[test]
    fn saves_are_copied_whole() {
        let d = scratch("saves");
        let saves = d.join("saves");
        std::fs::create_dir_all(saves.join("slot1")).unwrap();
        std::fs::write(saves.join("slot1").join("data.bin"), b"12345").unwrap();
        std::fs::write(saves.join("profile.bin"), b"12").unwrap();
        let to = back_up(&saves, &d.join("backups"), "20261217-1500").unwrap();
        assert_eq!(std::fs::read(to.join("slot1").join("data.bin")).unwrap(), b"12345");
        assert_eq!(entries(&saves).iter().map(|e| e.bytes).sum::<u64>(), 7);
        assert!(back_up(&d.join("none"), &d.join("backups"), "x").is_err());
    }

    #[test]
    fn a_tail_starts_at_a_whole_line() {
        let d = scratch("tail");
        let p = d.join("play.log");
        std::fs::write(&p, "first line\nsecond line\nthird\n").unwrap();
        assert_eq!(tail(&p, 1000).unwrap(), "first line\nsecond line\nthird\n");
        assert_eq!(tail(&p, 15).unwrap(), "third\n");
        assert_eq!(level("2026-12-17T10:00:00Z  WARN x: y"), 1);
        assert_eq!(level("2026-12-17T10:00:00Z ERROR x: y"), 2);
        assert_eq!(level("2026-12-17T10:00:00Z  INFO x: WARN in text"), 0);
    }
}
