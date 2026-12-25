//! The shaders prepared from the launcher (AURIX 0.4.7): the game's own start run with its
//! window off the screen and no sound (`LARP_PREPARE_ONLY`), which writes how far it is in a
//! small file (`LARP_PREPARE_FILE`) the launcher draws its bar from. `<file>.stop` asks it to
//! end; what is made by then is kept.

use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::paths::Layer;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    /// The game is starting; nothing counted yet.
    #[default]
    Starting,
    Making,
    /// Writing the last ones to the disk.
    Saving,
    Done,
    Stopped,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub phase: Phase,
    pub made: u64,
    pub of: u64,
    pub ms: u64,
}

/// The file's line, `<state> <made> <of> <ms>`; none while it is half written or of another kind.
pub fn parse(line: &str) -> Option<State> {
    let mut p = line.split_whitespace();
    let phase = match p.next()? {
        "making" => Phase::Making,
        "saving" => Phase::Saving,
        "done" => Phase::Done,
        "stopped" => Phase::Stopped,
        _ => return None,
    };
    let mut n = || p.next()?.parse::<u64>().ok();
    Some(State { phase, made: n()?, of: n()?, ms: n()? })
}

pub fn file(layer: &Layer) -> PathBuf {
    layer.home.join("logs").join("prepare.txt")
}

fn stop_file(file: &Path) -> PathBuf {
    let mut name = file.as_os_str().to_owned();
    name.push(".stop");
    PathBuf::from(name)
}

/// A preparation under way.
pub struct Run {
    file: PathBuf,
    child: std::process::Child,
    /// The game starts by itself once the shaders are made.
    pub then_play: bool,
    pub state: State,
    /// When it was asked to stop.
    stopping: Option<Instant>,
    /// When the count began, and what was made by then (for the time left).
    counted: Option<(Instant, u64)>,
}

/// What a look at the run found.
#[derive(Debug, PartialEq, Eq)]
pub enum Look {
    Going,
    /// It ended: as it should, or before it was done (its last state).
    Ended,
}

/// Nothing left of an earlier run.
pub fn clean(file: &Path) {
    let _ = std::fs::remove_file(file);
    let _ = std::fs::remove_file(stop_file(file));
}

impl Run {
    pub fn new(file: PathBuf, child: std::process::Child, then_play: bool) -> Run {
        Run { file, child, then_play, state: State::default(), stopping: None, counted: None }
    }

    pub fn look(&mut self) -> Look {
        // Asked before the file is read: what a run writes last is read after its end is seen.
        let ended = matches!(self.child.try_wait(), Ok(Some(_)));
        if let Some(s) = std::fs::read_to_string(&self.file).ok().and_then(|t| parse(&t)) {
            if s.phase == Phase::Making && s.of > 0 && self.counted.is_none() {
                self.counted = Some((Instant::now(), s.made));
            }
            self.state = s;
        }
        // Asked to stop and still there: ended by force.
        if !ended && self.stopping.is_some_and(|t| t.elapsed().as_secs() >= 25) {
            let _ = self.child.kill();
        }
        if ended {
            clean(&self.file);
            return Look::Ended;
        }
        Look::Going
    }

    /// Its stand-in's end.
    #[cfg(test)]
    pub fn end_for_tests(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    pub fn stop(&mut self) {
        if self.stopping.is_none() {
            self.stopping = Some(Instant::now());
            let _ = std::fs::write(stop_file(&self.file), "");
            // Nothing is counted yet, so nobody reads the file: nothing is lost by ending it.
            if self.state.phase == Phase::Starting {
                let _ = self.child.kill();
            }
        }
    }

    pub fn stopping(&self) -> bool {
        self.stopping.is_some()
    }

    /// How much is made, 0 to 1.
    pub fn part(&self) -> f32 {
        part(&self.state)
    }

    /// The seconds left at the pace so far; none until it can be told.
    pub fn left_s(&self) -> Option<u64> {
        let (at, from) = self.counted?;
        left_s(&self.state, at.elapsed().as_secs_f64(), from)
    }
}

fn part(s: &State) -> f32 {
    match s.phase {
        Phase::Starting | Phase::Stopped => 0.0,
        Phase::Saving | Phase::Done => 1.0,
        Phase::Making if s.of == 0 => 0.0,
        Phase::Making => (s.made as f64 / s.of as f64).min(1.0) as f32,
    }
}

fn left_s(s: &State, elapsed: f64, from: u64) -> Option<u64> {
    let made = s.made.saturating_sub(from);
    if s.phase != Phase::Making || elapsed < 4.0 || made < 20 || s.of <= s.made {
        return None;
    }
    Some((elapsed * (s.of - s.made) as f64 / made as f64).ceil() as u64)
}

/// The launcher closed meanwhile: the game's program is not left running with no window.
impl Drop for Run {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            self.stop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_is_read_and_a_half_written_one_is_not() {
        assert_eq!(parse("making 12 340 5600\n"), Some(State { phase: Phase::Making, made: 12, of: 340, ms: 5600 }));
        assert_eq!(parse("done 340 340 61000").map(|s| s.phase), Some(Phase::Done));
        for bad in ["", "making", "making 12 34", "other 1 2 3"] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_bar_and_the_time_left() {
        let s = |phase, made, of| State { phase, made, of, ms: 0 };
        assert_eq!(part(&s(Phase::Making, 50, 200)), 0.25);
        assert_eq!(part(&s(Phase::Making, 0, 0)), 0.0);
        assert_eq!(part(&s(Phase::Done, 5, 5)), 1.0);
        assert_eq!(left_s(&s(Phase::Making, 100, 400), 10.0, 0), Some(30));
        assert_eq!(left_s(&s(Phase::Making, 100, 400), 1.0, 0), None);
        assert_eq!(left_s(&s(Phase::Saving, 400, 400), 10.0, 0), None);
    }
}
