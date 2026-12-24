//! AURIX 0.4.32: what is changed here while the game runs, in the game at once.
//!
//! The game's files are read as it starts, so the values changed alone go to `aurix-live.ini`
//! beside its `settings.ini`, in the format F10 exports; the game takes the file within half a
//! second, puts each value where F10 would, and answers in `aurix-live-done.ini`. A game that
//! never answers (one from before) has them written to its files once it is closed ([`settle`]).

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::paths::Layer;
use crate::play;
use crate::settings::Settings;

const ASKED: &str = "aurix-live.ini";
const DONE: &str = "aurix-live-done.ini";
/// A choice still being turned is waited for, and the game for its answer.
pub const STILL: Duration = Duration::from_millis(250);
const ANSWER: Duration = Duration::from_secs(3);
const SECTIONS: [&str; 3] = ["settings", "menu", "controls"];

/// A section, a key and its value.
type Value = (&'static str, String, String);

/// What the change means for the game being played.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Told {
    /// All of it is in the game.
    Now,
    /// Some or all of it waits for the next start.
    Next,
}

#[derive(Default)]
pub struct Live {
    /// The choices before the change, and when it last changed.
    from: Option<(Settings, Instant)>,
    /// Sent, and not answered yet; whether a part of it waits for the next start anyway.
    sent: Option<(Instant, bool)>,
}

impl Live {
    /// The choices changed from `before`.
    pub fn changed(&mut self, before: &Settings) {
        self.from = Some((self.from.take().map_or_else(|| before.clone(), |(first, _)| first), Instant::now()));
    }

    /// Nothing on its way to the game.
    pub fn idle(&self) -> bool {
        self.from.is_none() && self.sent.is_none()
    }

    /// Sends what is to be sent and takes the answer; what to tell, once.
    pub fn step(&mut self, s: &Settings, layer: Option<&Layer>) -> Option<Told> {
        if self.idle() {
            return None;
        }
        // (No game's folder: nothing to send it to.)
        let Some(dir) = folder(s, layer) else {
            *self = Live::default();
            return None;
        };
        if self.from.as_ref().is_some_and(|(_, at)| at.elapsed() >= STILL) {
            let (before, _) = self.from.take()?;
            let (values, next) = change(&before, s, layer);
            if values.is_empty() {
                return next.then_some(Told::Next);
            }
            let _ = std::fs::remove_file(dir.join(DONE));
            if send(&dir, values).is_err() {
                return Some(Told::Next);
            }
            self.sent = Some((Instant::now(), next));
        }
        let (at, next) = self.sent?;
        if let Ok(answer) = std::fs::read_to_string(dir.join(DONE)) {
            let _ = std::fs::remove_file(dir.join(DONE));
            self.sent = None;
            return Some(if next || answer.contains("restart = 1") { Told::Next } else { Told::Now });
        }
        if at.elapsed() >= ANSWER {
            self.sent = None;
            return Some(Told::Next);
        }
        None
    }
}

/// The folder of the game's `settings.ini`.
fn folder(s: &Settings, layer: Option<&Layer>) -> Option<PathBuf> {
    Some(layer?.home.join("data").join(crate::paths::title_id(s.get("game_dir"))?))
}

/// The game's values that differ between two choices, and whether any of the others the game
/// only reads as it starts does.
fn change(before: &Settings, now: &Settings, layer: Option<&Layer>) -> (Vec<Value>, bool) {
    let mut out: Vec<Value> = Vec::new();
    let ((file, menu), (file_was, menu_was)) = (play::menu_choices(now, layer), play::menu_choices(before, layer));
    for (section, new, old) in [("settings", file, file_was), ("menu", menu, menu_was)] {
        out.extend(new.into_iter().filter(|kv| !old.contains(kv)).map(|(k, v)| (section, k.to_owned(), v)));
    }
    let differs = |key: &str| before.get(key) != now.get(key);
    if differs("keyboard") && matches!(now.get("keyboard"), "classic" | "modern" | "custom") {
        out.push(("controls", "profile".into(), now.get("keyboard").into()));
    }
    if differs("mouse_sens") {
        out.push(("controls", "sensitivity".into(), play::sensitivity(now)));
    }
    if differs("invert_y") {
        out.push(("controls", "invert_y".into(), if now.on("invert_y") { "1" } else { "0" }.into()));
    }
    // The window's mode and the keyboard's camera are variables too, and in the files besides.
    let start = |s: &Settings| {
        let mut env = layer.map_or_else(Vec::new, |l| play::environment(s, l, true, "0"));
        env.retain(|(k, _)| !matches!(k.as_str(), "LARP_DISPLAY_MODE" | "LARP_MNK"));
        (env, play::arguments(s))
    };
    (out, start(before) != start(now))
}

/// `values` left for the game, with those it has not taken yet.
fn send(dir: &Path, values: Vec<Value>) -> std::io::Result<()> {
    let asked = dir.join(ASKED);
    let mut all = std::fs::read_to_string(&asked).map(|t| values_of(&t)).unwrap_or_default();
    for (section, key, value) in values {
        all.retain(|(s, k, _)| (*s, k.as_str()) != (section, key.as_str()));
        all.push((section, key, value));
    }
    let mut text = "[aurix-settings]\r\nformat = aurix-settings\r\nversion = 1\r\n".to_owned();
    for section in SECTIONS {
        text.push_str(&format!("[{section}]\r\n"));
        for (_, k, v) in all.iter().filter(|(s, ..)| *s == section) {
            text.push_str(&format!("{k} = {v}\r\n"));
        }
    }
    // Whole, or not there: the game may look at any time.
    let new = dir.join("aurix-live-new.ini");
    std::fs::write(&new, text)?;
    std::fs::rename(&new, &asked)
}

fn values_of(text: &str) -> Vec<Value> {
    let mut section = None;
    let mut out = Vec::new();
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = SECTIONS.into_iter().find(|s| *s == name);
        } else if let (Some(section), Some((k, v))) = (section, line.split_once('=')) {
            out.push((section, k.trim().to_owned(), v.trim().to_owned()));
        }
    }
    out
}

/// With the game closed: what it never took goes to its files, so that they hold what was chosen
/// here last.
pub fn settle(s: &Settings, layer: Option<&Layer>) {
    let Some((dir, layer)) = folder(s, layer).zip(layer) else { return };
    let _ = std::fs::remove_file(dir.join(DONE));
    let asked = dir.join(ASKED);
    let Ok(text) = std::fs::read_to_string(&asked) else { return };
    let values = values_of(&text);
    for (section, path) in [("settings", dir.join("settings.ini")), ("menu", dir.join("menu_style.ini")), ("controls", play::controls_ini(layer))] {
        let of: Vec<(&str, String)> = values.iter().filter(|(s, ..)| *s == section).map(|(_, k, v)| (k.as_str(), v.clone())).collect();
        if !of.is_empty() {
            let _ = play::set_ini_lines(&path, &of);
        }
    }
    let _ = std::fs::remove_file(asked);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(name: &str) -> (Settings, Layer, PathBuf) {
        let (s, layer) = play::for_tests(name);
        let dir = folder(&s, Some(&layer)).unwrap();
        std::fs::create_dir_all(&dir).unwrap();
        (s, layer, dir)
    }

    #[test]
    fn the_changed_values_alone_are_sent() {
        let (before, layer, _) = place("live-change");
        let mut now = before.clone();
        assert_eq!(change(&before, &now, Some(&layer)), (Vec::new(), false));
        // The window: at once, though PLAY gives it as a variable too.
        now.set("window_mode", "windowed");
        assert_eq!(change(&before, &now, Some(&layer)), (vec![("settings", "borderless".into(), "off".into())], false));
        now.set("mouse_sens", "1.5");
        now.set("perf_panel", "small");
        let (values, next) = change(&before, &now, Some(&layer));
        assert!(!next && values.contains(&("controls", "sensitivity".into(), "1.5".into())) && values.contains(&("menu", "perf_overlay".into(), "mini".into())), "{values:?}");
        // The filtering of textures is read once, and the launcher's own choices are none of the game's.
        let mut start = before.clone();
        start.set("anisotropy", if before.get("anisotropy") == "8" { "4" } else { "8" });
        assert_eq!(change(&before, &start, Some(&layer)), (Vec::new(), true));
        let mut own = before.clone();
        own.set("pad_sound", "off");
        assert_eq!(change(&before, &own, Some(&layer)), (Vec::new(), false));
    }

    #[test]
    fn a_change_goes_to_the_game_and_its_answer_is_told_once() {
        let (mut s, layer, dir) = place("live-send");
        let mut live = Live::default();
        let turn = |live: &mut Live, s: &mut Settings, key: &str, value: &str| {
            let before = s.clone();
            s.set(key, value);
            live.changed(&before);
        };
        turn(&mut live, &mut s, "window_mode", "windowed");
        assert!(!live.idle() && live.step(&s, Some(&layer)).is_none() && !dir.join(ASKED).exists(), "waited for");
        std::thread::sleep(STILL);
        assert_eq!(live.step(&s, Some(&layer)), None);
        let text = std::fs::read_to_string(dir.join(ASKED)).unwrap();
        assert_eq!(values_of(&text), [("settings", "borderless".to_owned(), "off".to_owned())]);
        // With no game's folder nothing waits.
        let mut lost = Live::default();
        lost.changed(&s);
        assert!(lost.step(&s, None).is_none() && lost.idle());
        // Another before the game took the first: both.
        turn(&mut live, &mut s, "invert_y", "on");
        std::thread::sleep(STILL);
        live.step(&s, Some(&layer));
        assert_eq!(values_of(&std::fs::read_to_string(dir.join(ASKED)).unwrap()).len(), 2);
        std::fs::remove_file(dir.join(ASKED)).unwrap();
        std::fs::write(dir.join(DONE), "applied = 2\r\nskipped = 0\r\nrestart = 0\r\n").unwrap();
        assert_eq!(live.step(&s, Some(&layer)), Some(Told::Now));
        assert!(live.idle() && live.step(&s, Some(&layer)).is_none() && !dir.join(DONE).exists());
        turn(&mut live, &mut s, "resolution", "1280x720");
        std::thread::sleep(STILL);
        live.step(&s, Some(&layer));
        std::fs::write(dir.join(DONE), "applied = 1\r\nskipped = 0\r\nrestart = 1\r\n").unwrap();
        assert_eq!(live.step(&s, Some(&layer)), Some(Told::Next));
    }

    #[test]
    fn what_the_game_never_took_is_in_its_files_once_it_is_closed() {
        let (mut s, layer, dir) = place("live-settle");
        std::fs::write(dir.join("settings.ini"), "; kept\r\nborderless = on\r\n").unwrap();
        s.set("window_mode", "windowed");
        send(&dir, vec![("settings", "borderless".into(), "off".into()), ("controls", "sensitivity".into(), "1.5".into())]).unwrap();
        settle(&s, Some(&layer));
        assert!(!dir.join(ASKED).exists());
        assert_eq!(std::fs::read_to_string(dir.join("settings.ini")).unwrap(), "; kept\r\nborderless = off\r\n");
        assert!(std::fs::read_to_string(play::controls_ini(&layer)).unwrap().contains("sensitivity = 1.5"));
        play::sync_from_game(&mut s, Some(&layer));
        assert_eq!((s.get("window_mode"), s.get("mouse_sens")), ("windowed", "1.5"));
    }
}
