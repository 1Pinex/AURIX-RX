//! AURIX 0.4.32: the launcher's own sounds, all of its version for a pad: as it opens, a call of two notes, then the symbol's
//! four pieces locking into place and a chord; and a short one for each thing a press does there. All of them are made
//! here, from sines and noise, once, and mixed on a thread of their own, so that none cuts another short. The sound card is
//! open only while something plays.

use std::f32::consts::TAU;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::OnceLock;
use std::time::Duration;

const RATE: f32 = 48_000.0;
/// When the symbol's pieces lock, and when it is whole: the picture's times too (`ui/pad_mode.rs`), in seconds.
pub const LOCKS: [f32; 4] = [1.98, 2.12, 2.26, 2.40];
pub const WHOLE: f32 = 2.46;
/// How long before the picture's the sound's own times are: what Windows takes to start it.
const AHEAD: f32 = 0.05;

/// What is heard.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cue {
    /// A pad is known: the two notes alone, and with the symbol after them.
    Found,
    Whole,
    /// From one thing to the next, on (true) or back; and where there is no next one.
    Move(bool),
    Edge,
    /// A value a step up (true) or down.
    Change(bool),
    Accept,
    Back,
    Tab(bool),
    /// The way out.
    Leave,
}

const CUES: [Cue; 12] = [
    Cue::Found,
    Cue::Whole,
    Cue::Move(false),
    Cue::Move(true),
    Cue::Edge,
    Cue::Change(false),
    Cue::Change(true),
    Cue::Accept,
    Cue::Back,
    Cue::Tab(false),
    Cue::Tab(true),
    Cue::Leave,
];

/// Both sides of a sound being made.
struct Take(Vec<[f32; 2]>);

impl Take {
    fn new(seconds: f32) -> Take {
        Take(vec![[0.0; 2]; (seconds * RATE) as usize])
    }

    /// Adds `make` (of the seconds since `from`) for `long` seconds, `side` from -1 (left) to 1.
    fn add(&mut self, from: f32, long: f32, side: f32, mut make: impl FnMut(f32) -> f32) {
        let first = (from * RATE) as usize;
        let (l, r) = ((1.0 - side).min(1.0), (1.0 + side).min(1.0));
        for (n, s) in self.0.iter_mut().skip(first).take((long * RATE) as usize).enumerate() {
            let v = make(n as f32 / RATE);
            s[0] += v * l;
            s[1] += v * r;
        }
    }

    /// A room around it: four echoes a side that feed themselves.
    fn room(&mut self, wet: f32) {
        for side in 0..2 {
            for (delay, back) in [(1693, 0.76), (1759, 0.75), (1621, 0.77), (1547, 0.78)] {
                let mut line = vec![0.0f32; delay + side * 37];
                let (mut at, mut dull) = (0, 0.0f32);
                for s in &mut self.0 {
                    let out = line[at];
                    dull += (out - dull) * 0.45;
                    line[at] = s[side] * 0.25 + dull * back;
                    at = (at + 1) % line.len();
                    s[side] += out * wet;
                }
            }
        }
    }

    /// Its samples, the loudest at `peak`, out in the last `tail` seconds.
    fn done(mut self, peak: f32, tail: f32) -> Vec<[f32; 2]> {
        let loudest = self.0.iter().flatten().fold(1.0e-6f32, |m, v| m.max(v.abs()));
        let (n, tail) = (self.0.len(), tail * RATE);
        for (i, s) in self.0.iter_mut().enumerate() {
            let k = peak / loudest * ((n - i - 1) as f32 / tail).min(1.0);
            *s = s.map(|v| v * k);
        }
        self.0
    }
}

/// White noise, the same each time.
fn noise() -> impl FnMut() -> f32 {
    let mut x = 0x2F6E_2B1Du32;
    move || {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        x as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

/// The two notes of a pad that is known.
fn call(t: &mut Take) {
    for (from, tone, side) in [(0.06, 659.26, -0.25), (0.19, 987.77, 0.25)] {
        t.add(from, 1.0, side, |s| {
            let of = |k: f32, fade: f32| (TAU * tone * k * s).sin() * (-s * fade).exp();
            (1.0 - (-s * 420.0).exp()) * 0.20 * (of(1.0, 5.5) + 0.34 * of(2.01, 9.0) + 0.12 * of(3.98, 15.0))
        });
    }
}

fn short() -> Vec<[f32; 2]> {
    let mut t = Take::new(1.5);
    call(&mut t);
    t.room(0.20);
    t.done(0.30, 0.4)
}

fn whole() -> Vec<[f32; 2]> {
    let mut t = Take::new(4.6);
    let whole = WHOLE - AHEAD;
    call(&mut t);
    // Something comes: a breath of noise that opens, and a low tone that climbs.
    let from = 1.10;
    let long = whole - from;
    let (mut n, mut low) = (noise(), 0.0f32);
    t.add(from, long, 0.0, |s| {
        let k = s / long;
        low += (n() - low) * (0.02 + 0.30 * k * k);
        low * k * k * 0.34
    });
    let mut turn = 0.0f32;
    t.add(from, long, 0.0, |s| {
        let k = s / long;
        turn += TAU * 48.0 * 4.0f32.powf(k * k) / RATE;
        turn.sin() * k * k * 0.16
    });
    // Each piece: metal, a little higher each time, and its weight.
    for (i, (lock, side)) in LOCKS.into_iter().zip([-0.45, 0.45, -0.25, 0.25]).enumerate() {
        let tone = 392.0 * [1.0, 1.122, 1.26, 1.498][i];
        t.add(lock - AHEAD, 0.5, side, |s| {
            let ring = [(1.0, 1.0), (2.76, 0.5), (5.40, 0.28), (8.93, 0.14)].iter().map(|(k, g)| (TAU * tone * k * s).sin() * g * (-s * (14.0 + 5.0 * k)).exp()).sum::<f32>();
            ring * 0.15 + (TAU * (62.0 + 40.0 * (-s * 40.0).exp()) * s).sin() * (-s * 24.0).exp() * 0.26
        });
    }
    // Whole: the ground goes, and the chord stands (A with its ninth).
    let mut turn = 0.0f32;
    t.add(whole, 1.6, 0.0, |s| {
        turn += TAU * (41.0 + 75.0 * (-s * 11.0).exp()) / RATE;
        turn.sin() * (-s * 3.0).exp() * 0.60
    });
    let (mut n, mut low) = (noise(), 0.0f32);
    t.add(whole, 0.5, 0.0, |s| {
        low += (n() - low) * (0.10 + 0.5 * (-s * 20.0).exp());
        low * (-s * 13.0).exp() * 0.30
    });
    for (n, tone) in [110.0f32, 164.81, 220.0, 277.18, 329.63, 493.88].into_iter().enumerate() {
        for (side, off) in [(-0.6, 0.9985), (0.6, 1.0015)] {
            t.add(whole, 2.1, side, |s| {
                let voice = (1..=4).map(|h| (TAU * tone * off * h as f32 * s).sin() * (h as f32).powf(-1.5) * (-s * 0.9 * (h - 1) as f32).exp()).sum::<f32>();
                voice * (1.0 - (-s * 26.0).exp()) * (-s * 1.75).exp() * if n == 0 { 0.075 } else { 0.05 }
            });
        }
    }
    for (tone, side) in [(1760.0, -0.7), (2217.46, 0.7), (2637.02, 0.0)] {
        t.add(whole + 0.10, 1.9, side, |s| (TAU * tone * s).sin() * (0.7 + 0.3 * (TAU * 5.5 * s).sin()) * (1.0 - (-s * 9.0).exp()) * (-s * 2.4).exp() * 0.016);
    }
    t.room(0.22);
    t.done(0.42, 0.4)
}

/// A note of a glassy bar: its own tone and two above it that go sooner.
fn bar(t: &mut Take, from: f32, tone: f32, side: f32, fade: f32, loud: f32) {
    t.add(from, (6.0 / fade).min(1.2), side, |s| {
        let of = |k: f32, more: f32| (TAU * tone * k * s).sin() * (-s * fade * more).exp();
        (1.0 - (-s * 900.0).exp()) * loud * (of(1.0, 1.0) + 0.30 * of(2.0, 1.7) + 0.10 * of(4.1, 3.0))
    });
}

/// A breath of noise that rises (`up`) or falls, `long` seconds.
fn breath(t: &mut Take, long: f32, up: bool, loud: f32) {
    let (mut n, mut low, mut lower) = (noise(), 0.0f32, 0.0f32);
    t.add(0.0, long, 0.0, |s| {
        let k = s / long;
        let open = if up { k } else { 1.0 - k };
        low += (n() - low) * (0.08 + 0.35 * open);
        lower += (low - lower) * 0.06;
        (low - lower) * (std::f32::consts::PI * k).sin().powi(2) * loud
    });
}

fn make(cue: Cue) -> Vec<[f32; 2]> {
    let mut t = Take::new(0.42);
    match cue {
        Cue::Found => short(),
        Cue::Whole => whole(),
        Cue::Move(on) => {
            let tone = if on { 1396.91 } else { 1567.98 };
            bar(&mut t, 0.0, tone, 0.0, 62.0, 1.0);
            t.add(0.0, 0.05, 0.0, |s| (TAU * 240.0 * s).sin() * (-s * 90.0).exp() * 0.5);
            t.room(0.05);
            t.done(0.085, 0.1)
        }
        Cue::Edge => {
            t.add(0.0, 0.2, 0.0, |s| (TAU * (118.0 + 60.0 * (-s * 60.0).exp()) * s).sin() * (-s * 34.0).exp());
            t.done(0.13, 0.1)
        }
        Cue::Change(up) => {
            let tones = if up { [1046.5, 1396.91] } else { [1396.91, 1046.5] };
            bar(&mut t, 0.0, tones[0], if up { -0.3 } else { 0.3 }, 48.0, 0.8);
            bar(&mut t, 0.045, tones[1], if up { 0.3 } else { -0.3 }, 34.0, 1.0);
            t.room(0.08);
            t.done(0.11, 0.1)
        }
        Cue::Accept => {
            bar(&mut t, 0.0, 783.99, -0.2, 26.0, 0.9);
            bar(&mut t, 0.055, 1174.66, 0.2, 15.0, 1.0);
            t.add(0.0, 0.12, 0.0, |s| (TAU * (90.0 + 60.0 * (-s * 50.0).exp()) * s).sin() * (-s * 38.0).exp() * 0.9);
            t.room(0.14);
            t.done(0.17, 0.15)
        }
        Cue::Back => {
            bar(&mut t, 0.0, 783.99, 0.2, 30.0, 0.9);
            bar(&mut t, 0.055, 523.25, -0.2, 20.0, 1.0);
            t.room(0.12);
            t.done(0.13, 0.15)
        }
        Cue::Tab(on) => {
            breath(&mut t, 0.17, on, 1.5);
            bar(&mut t, 0.03, if on { 987.77 } else { 880.0 }, if on { 0.35 } else { -0.35 }, 20.0, 0.55);
            t.room(0.12);
            t.done(0.13, 0.15)
        }
        Cue::Leave => {
            let mut t = Take::new(0.95);
            breath(&mut t, 0.30, false, 1.2);
            for (n, tone) in [987.77, 659.26, 493.88].into_iter().enumerate() {
                bar(&mut t, 0.07 * n as f32, tone, 0.3 - 0.3 * n as f32, 9.0, 0.8);
            }
            t.room(0.2);
            t.done(0.20, 0.3)
        }
    }
}

/// The one asked for, made the first time.
fn made(cue: Cue) -> &'static [[f32; 2]] {
    static MADE: [OnceLock<Vec<[f32; 2]>>; CUES.len()] = [const { OnceLock::new() }; CUES.len()];
    let n = CUES.iter().position(|c| *c == cue).unwrap_or(0);
    MADE[n].get_or_init(|| make(cue))
}

/// A sound that plays: where it is, and how much of it is left as it is ended.
struct Voice {
    cue: Cue,
    at: usize,
    /// How loud, 1 as it was made.
    loud: f32,
    out: Option<f32>,
}

/// What is heard now.
#[derive(Default)]
struct Mix(Vec<Voice>);

impl Mix {
    fn take(&mut self, what: Option<(Cue, f32)>) {
        match what {
            Some((cue, loud)) => {
                // (The same one again, as a way is held: the last one gives way.)
                for v in self.0.iter_mut().filter(|v| v.cue == cue) {
                    v.out.get_or_insert(1.0);
                }
                self.0.push(Voice { cue, at: 0, loud, out: None });
            }
            None => self.0.iter_mut().for_each(|v| v.out = v.out.or(Some(1.0))),
        }
    }

    /// The next samples into `to`: past what can be heard whole, gently less.
    fn fill(&mut self, to: &mut [[i16; 2]]) {
        let mut sum = vec![[0.0f32; 2]; to.len()];
        for v in &mut self.0 {
            let all = made(v.cue);
            for s in &mut sum {
                let (Some(one), false) = (all.get(v.at), v.out.is_some_and(|k| k <= 0.0)) else {
                    v.at = all.len();
                    break;
                };
                let k = v.out.unwrap_or(1.0) * v.loud;
                (s[0], s[1]) = (s[0] + one[0] * k, s[1] + one[1] * k);
                v.at += 1;
                // A twelfth of a second for what is ended.
                v.out = v.out.map(|k| k - 12.0 / RATE);
            }
        }
        self.0.retain(|v| v.at < made(v.cue).len());
        for (to, s) in to.iter_mut().zip(sum) {
            *to = s.map(|v| (soft(v) * 32767.0) as i16);
        }
    }
}

/// `v` up to 0.7, then ever less more, never 1.
fn soft(v: f32) -> f32 {
    const FROM: f32 = 0.7;
    let over = v.abs() - FROM;
    if over <= 0.0 { v } else { v.signum() * (FROM + (1.0 - FROM) * (over / (1.0 - FROM)).tanh()) }
}

/// Windows' sound, by blocks of a hundredth of a second.
mod card {
    use super::{Mix, RATE};
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::Media::Audio::{
        CALLBACK_EVENT, HWAVEOUT, WAVE_FORMAT_PCM, WAVE_MAPPER, WAVEFORMATEX, WAVEHDR, WHDR_DONE, waveOutClose, waveOutOpen, waveOutPrepareHeader, waveOutReset, waveOutUnprepareHeader, waveOutWrite,
    };
    use windows_sys::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

    const BLOCK: usize = 480;
    const BLOCKS: usize = 5;
    const HEAD: u32 = size_of::<WAVEHDR>() as u32;

    pub struct Card {
        out: HWAVEOUT,
        done: HANDLE,
        /// Windows reads both while a block plays.
        heads: Box<[WAVEHDR; BLOCKS]>,
        blocks: Box<[[[i16; 2]; BLOCK]; BLOCKS]>,
    }

    impl Card {
        pub fn open() -> Option<Card> {
            let form = WAVEFORMATEX { wFormatTag: WAVE_FORMAT_PCM as u16, nChannels: 2, nSamplesPerSec: RATE as u32, nAvgBytesPerSec: RATE as u32 * 4, nBlockAlign: 4, wBitsPerSample: 16, cbSize: 0 };
            let mut out = std::ptr::null_mut();
            // SAFETY: an event of ours, told as a block is done; both are closed with the card.
            unsafe {
                let done = CreateEventW(std::ptr::null(), 0, 0, std::ptr::null());
                if done.is_null() {
                    return None;
                }
                if waveOutOpen(&mut out, WAVE_MAPPER, &form, done as usize, 0, CALLBACK_EVENT) != 0 {
                    CloseHandle(done);
                    return None;
                }
                let mut card = Card { out, done, heads: Box::new([WAVEHDR::default(); BLOCKS]), blocks: Box::new([[[0; 2]; BLOCK]; BLOCKS]) };
                for (head, block) in card.heads.iter_mut().zip(card.blocks.iter_mut()) {
                    (head.lpData, head.dwBufferLength) = (block.as_mut_ptr().cast(), size_of_val(block) as u32);
                    waveOutPrepareHeader(out, head, HEAD);
                    // (As if it had been played: free.)
                    head.dwFlags |= WHDR_DONE;
                }
                Some(card)
            }
        }

        /// Fills the blocks that are done, in their order, then waits for the next one; false: the card is gone.
        pub fn turn(&mut self, next: &mut usize, mix: &mut Mix) -> bool {
            for _ in 0..BLOCKS {
                let head = &raw mut self.heads[*next];
                // SAFETY: a block of ours, which Windows leaves alone once it says that it is done.
                unsafe {
                    if (&raw const (*head).dwFlags).read_volatile() & WHDR_DONE == 0 {
                        break;
                    }
                    mix.fill(&mut self.blocks[*next]);
                    if waveOutWrite(self.out, head, HEAD) != 0 {
                        return false;
                    }
                }
                *next = (*next + 1) % BLOCKS;
            }
            // SAFETY: the event is ours. (A tenth of a second: a card that stopped says nothing.)
            unsafe { WaitForSingleObject(self.done, 100) };
            true
        }
    }

    impl Drop for Card {
        fn drop(&mut self) {
            // SAFETY: after the reset no block is Windows' any more.
            unsafe {
                waveOutReset(self.out);
                for head in self.heads.iter_mut() {
                    waveOutUnprepareHeader(self.out, head, HEAD);
                }
                waveOutClose(self.out);
                CloseHandle(self.done);
            }
        }
    }
}

/// Plays what is asked for; the card is closed again a while after the last of it.
fn run(asked: &Receiver<Option<(Cue, f32)>>) {
    const STAYS: u32 = 300;
    while let Ok(first) = asked.recv() {
        let mut mix = Mix::default();
        mix.take(first);
        let Some(mut card) = card::Card::open() else { continue };
        let (mut next, mut still) = (0, 0);
        while still < STAYS {
            loop {
                match asked.recv_timeout(Duration::ZERO) {
                    Ok(what) => mix.take(what),
                    Err(RecvTimeoutError::Timeout) => break,
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            }
            still = if mix.0.is_empty() { still + 1 } else { 0 };
            if !card.turn(&mut next, &mut mix) {
                break;
            }
        }
    }
}

fn ask(what: Option<(Cue, f32)>) {
    static TO: OnceLock<Sender<Option<(Cue, f32)>>> = OnceLock::new();
    #[cfg(test)]
    tests::HEARD.with_borrow_mut(|h| h.push(what.map(|(cue, _)| cue)));
    if cfg!(test) {
        return;
    }
    let to = TO.get_or_init(|| {
        let (to, asked) = channel();
        // (No thread: no sound, and nothing else is lost.)
        let _ = std::thread::Builder::new().name("aurix sound".into()).spawn(move || run(&asked));
        to
    });
    let _ = to.send(what);
}

/// Makes them all, on a thread of its own, so that they are there when a pad is.
pub fn prepare() {
    let _ = std::thread::Builder::new().name("aurix sounds".into()).spawn(|| CUES.iter().map(|c| made(*c).len()).sum::<usize>());
}

/// How loud a sound is at the volume `percent` (of a hundred): at 70, as it was made.
pub fn loudness(percent: &str) -> f32 {
    (percent.parse().unwrap_or(70.0f32).clamp(0.0, 100.0) / 70.0).powf(1.5)
}

/// Plays it, as loud as [`loudness`] says, and does not wait.
pub fn play(cue: Cue, loud: f32) {
    ask(Some((cue, loud)));
}

/// Ends what plays.
pub fn stop() {
    ask(None);
}

#[cfg(test)]
pub mod tests {
    use super::*;

    thread_local! {
        /// What this thread asked to hear (none: to end it).
        pub static HEARD: std::cell::RefCell<Vec<Option<Cue>>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    /// What was asked for since the last call.
    pub fn heard() -> Vec<Option<Cue>> {
        HEARD.take()
    }

    /// The loudest of `long` seconds from `from`.
    fn loud(s: &[[f32; 2]], from: f32, long: f32) -> f32 {
        let at = |t: f32| ((t * RATE) as usize).min(s.len());
        s[at(from)..at(from + long)].iter().flatten().fold(0.0, |m, v| m.max(v.abs()))
    }

    fn seconds(s: &[[f32; 2]]) -> f32 {
        s.len() as f32 / RATE
    }

    /// A WAV file of them, to listen to or look at.
    fn wav(name: &str, all: &[[i16; 2]]) {
        let Some(dir) = std::env::var_os("AURIX_PANEL_SHOT") else { return };
        let bytes = (all.len() * 4) as u32;
        let mut out = Vec::from(*b"RIFF");
        out.extend((36 + bytes).to_le_bytes());
        out.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
        out.extend((RATE as u32).to_le_bytes());
        out.extend((RATE as u32 * 4).to_le_bytes());
        out.extend(b"\x04\0\x10\0data");
        out.extend(bytes.to_le_bytes());
        out.extend(all.iter().flatten().flat_map(|v| v.to_le_bytes()));
        std::fs::write(std::path::Path::new(&dir).join(name), out).unwrap();
    }

    #[test]
    fn the_opening_sounds_start_and_end_in_silence_at_their_loudness() {
        for (s, peak) in [(short(), 0.30), (whole(), 0.42)] {
            assert!((loud(&s, 0.0, 9.0) - peak).abs() < 0.01);
            assert!(loud(&s, 0.0, 0.05) < 0.0013);
            assert!(loud(&s, seconds(&s) - 0.03, 0.02) < 0.002);
        }
    }

    /// Each press's sound is short, soft beside the opening's, and there at once.
    #[test]
    fn the_sounds_of_the_presses_are_short_and_soft() {
        let mut all = Vec::new();
        for cue in &CUES[2..] {
            let s = make(*cue);
            let peak = loud(&s, 0.0, 9.0);
            assert!((0.05..=0.21).contains(&peak), "{cue:?} {peak}");
            assert!(seconds(&s) < 1.0 && loud(&s, seconds(&s) - 0.004, 0.004) < 0.001, "{cue:?}");
            assert!(loud(&s, 0.0, 0.06) > peak * 0.3, "{cue:?} comes late");
            // Nothing jumps: no crackle at its start or end.
            assert!(s[0][0].abs() < 0.01, "{cue:?}");
            all.extend(s.iter().map(|v| v.map(|v| (v * 32767.0) as i16)).chain(std::iter::repeat_n([0; 2], 12_000)));
        }
        wav("presses.wav", &all);
    }

    /// Each piece is heard as it locks, and the most of it as the symbol is whole.
    #[test]
    fn the_sound_goes_with_the_picture() {
        let s = whole();
        let full = loud(&s, WHOLE - AHEAD, 0.25);
        assert!(full >= loud(&s, 0.0, WHOLE - AHEAD - 0.01));
        for lock in LOCKS {
            assert!(loud(&s, lock - AHEAD, 0.03) * 10.0 > full, "nothing at {lock}");
        }
        wav("whole.wav", &s.iter().map(|v| v.map(|v| (v * 32767.0) as i16)).collect::<Vec<_>>());
    }

    #[test]
    fn the_volume_makes_them_louder_and_softer() {
        let all: Vec<f32> = (0..=10).map(|n| loudness(&(n * 10).to_string())).collect();
        assert!(all[0] == 0.0 && all[7] == 1.0 && all[10] < 1.8 && all.is_sorted());
        assert_eq!((loudness("x"), loudness("900")), (1.0, all[10]));
        let peak = |loud: f32| {
            let (mut mix, mut out) = (Mix::default(), vec![[0i16; 2]; 9600]);
            mix.take(Some((Cue::Move(true), loud)));
            mix.fill(&mut out);
            out.iter().map(|v| v[0].unsigned_abs()).max().unwrap()
        };
        assert!(peak(all[2]) < peak(1.0) / 4 && peak(1.0) < peak(all[10]) && peak(0.0) == 0);
    }

    #[test]
    fn sounds_are_mixed_and_ended_softly() {
        let (mut mix, mut out) = (Mix::default(), vec![[0i16; 2]; 480]);
        mix.take(Some((Cue::Whole, 1.0)));
        mix.take(Some((Cue::Move(true), 1.0)));
        mix.fill(&mut out);
        assert_eq!(mix.0.len(), 2);
        // The same again: one goes as the other comes.
        mix.take(Some((Cue::Move(true), 1.0)));
        assert_eq!(mix.0.iter().filter(|v| v.out.is_some()).count(), 1);
        for _ in 0..60 {
            mix.fill(&mut out);
        }
        assert_eq!(mix.0.len(), 1, "only the long one is left");
        mix.take(None);
        for _ in 0..10 {
            mix.fill(&mut out);
        }
        assert!(mix.0.is_empty());
        mix.fill(&mut out);
        assert!(out.iter().flatten().all(|v| *v == 0));
        assert!(soft(2.0) < 1.0 && soft(0.5) == 0.5);
    }
}
