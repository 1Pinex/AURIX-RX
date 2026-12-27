//! AURIX RX's performance panel: the frame rate measured in the layer's log (`logs\play.log`,
//! the last session, or live while the game runs), an estimate of the frame rate for the
//! settings picked, and how much of the card's video memory they need.
//!
//! The video-memory fit (pieces against 88% of the card's memory, "tight" within 0.55 GB,
//! trimming the settings until they fit) uses AURIX's own costs for its textures,
//! streaming budget, world and upscalers. The estimates are rough: the frame rate one is
//! calibrated by the player's own last session when there is one.

use crate::settings::Settings;

/// One session's frame rate, read from the layer's log.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Measure {
    /// Frames over time, without the first half minute (loading, shaders being made).
    pub fps: f64,
    /// The "1% low": 1000 over the 99th percentile of the times between presents, the median
    /// over the five-second windows.
    pub low: Option<f64>,
    /// How long it was measured over.
    pub seconds: f64,
    /// The last window's frame rate and time per frame (live).
    pub last: Option<f64>,
    pub last_ms: Option<f64>,
    /// The last windows' frame rates, oldest first (at most [`RECENT`]).
    pub recent: Vec<f32>,
}

/// How many windows the live line keeps (five seconds each: five minutes).
pub const RECENT: usize = 60;
/// The first seconds of play left out of a session's average.
pub const WARMUP_S: f64 = 30.0;
/// AURIX 0.4.29: a window that drew fewer than this many draws a frame was a menu or a loading
/// screen, not play, and is left out of the session's average and its lows: the title's menus
/// and loading screens draw 1 to 21 a frame at 60 frames a second, its streets thousands
/// (RX 5700 XT, 20/12/2026). Counted in, two and a half minutes of menu at 60 raised a session
/// of 23 to 30.
pub const MENU_DRAWS: f64 = 200.0;

/// The line without the terminal's colour codes (`ESC [ ... m`).
fn plain(line: &str) -> std::borrow::Cow<'_, str> {
    if !line.contains('\u{1b}') {
        return line.into();
    }
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' {
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(ch);
        }
    }
    out.into()
}

/// The number right after `key` in `line`, up to a space or a comma.
fn number_after(line: &str, key: &str) -> Option<f64> {
    let at = line.find(key)? + key.len();
    let rest = &line[at..];
    let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(rest.len());
    rest[..end].parse().ok()
}

/// One frame line's window.
struct Window {
    frames: f64,
    /// Milliseconds.
    span: f64,
    fps: f64,
    ms: f64,
    /// Draws a frame, where the line says them.
    draws: Option<f64>,
}

/// The number right before `key` in `line` (`7673 draws/frame`).
fn number_before(line: &str, key: &str) -> Option<f64> {
    let at = line.find(key)?;
    line[..at].rsplit(|c: char| c.is_whitespace() || c == ',').next()?.parse().ok()
}

/// The frame line's window. Its frames and time as the line says them (`fps window N frames in
/// T ms`); else, as AURIX's own layer writes the line (with no window), the frames the presents'
/// line just before it counted over the same five seconds (`presented`), or five seconds' worth.
fn frame_window(line: &str, presented: Option<f64>) -> Option<Window> {
    let head = line.find(" fps, ")?;
    let fps: f64 = line[..head].rsplit(|c: char| c.is_whitespace()).next()?.parse().ok()?;
    let ms = number_after(line, " fps, ")?;
    if !line[head..].contains("ms/frame") || !fps.is_finite() {
        return None;
    }
    let (frames, span) = match (number_after(line, "fps window "), number_after(line, " frames in ")) {
        (Some(n), Some(t)) => (n, t),
        _ if fps > 0.0 => {
            let n = presented.filter(|n| *n > 0.0).unwrap_or(fps * 5.0);
            (n, n / fps * 1e3)
        }
        _ => return None,
    };
    (frames > 0.0 && span > 0.0).then_some(Window { frames, span, fps, ms, draws: number_before(line, " draws/frame") })
}

/// The presents' line's window: the frames it was over, and the 99th percentile of the times
/// between them in milliseconds.
fn presents(line: &str) -> Option<(Option<f64>, Option<f64>)> {
    const KEY: &str = "times between presents over ";
    if !line.contains(KEY) {
        return None;
    }
    Some((number_after(line, KEY), number_after(line, "99th ").filter(|v| *v > 0.0)))
}

/// A session's frame rate from the log's text: the windows of play (not a menu nor a loading
/// screen, [`MENU_DRAWS`]), their first `warmup` seconds left out of the average.
pub fn parse(text: &str, warmup: f64) -> Option<Measure> {
    let (mut frames, mut ms_total, mut played) = (0.0f64, 0.0f64, 0.0f64);
    let mut lows = Vec::new();
    let mut m = Measure::default();
    let mut seen = false;
    let mut last_played = None;
    // The presents' line of the window whose frame line comes next.
    let mut before: Option<(Option<f64>, Option<f64>)> = None;
    let mut pace: Option<Pace> = None;
    for raw in text.lines() {
        let line = plain(raw);
        if let Some(p) = presents(&line) {
            before = Some(p);
            continue;
        }
        if let Some(p) = pace_in(&line) {
            pace = p;
            continue;
        }
        if changed_in_game(&line) {
            // AURIX 0.4.34: only what was played after the last change counts, with the cost of
            // the settings it ends with (a session begun native, turned to frame generation in F10
            // and kept with those settings' cost read as a card far slower than it is).
            (frames, ms_total, played) = (0.0, 0.0, 0.0);
            lows.clear();
            last_played = None;
            continue;
        }
        let Some(w) = frame_window(&line, before.and_then(|b| b.0)) else { continue };
        let p99 = before.take().and_then(|b| b.1);
        seen = true;
        m.last = Some(w.fps);
        m.last_ms = Some(w.ms);
        m.recent.push(w.fps as f32);
        if m.recent.len() > RECENT {
            m.recent.remove(0);
        }
        if w.draws.is_some_and(|d| d < MENU_DRAWS) {
            continue;
        }
        let held = pace.map_or(1.0, |p| p.card(w.fps));
        played += w.span / 1e3;
        last_played = Some(w.fps * held);
        if played > warmup {
            frames += w.frames * held;
            ms_total += w.span;
            if let Some(p99) = p99 {
                lows.push(1e3 / p99);
            }
        }
    }
    if !seen {
        return None;
    }
    if ms_total > 0.0 {
        m.fps = frames / (ms_total / 1e3);
        m.seconds = ms_total / 1e3;
    } else {
        // A short session: everything there is of play (none: the menu's, over no time).
        m.fps = last_played.or(m.last).unwrap_or(0.0);
        m.seconds = played;
    }
    if !lows.is_empty() {
        lows.sort_by(f64::total_cmp);
        m.low = Some(lows[lows.len() / 2]);
    }
    Some(m)
}

/// The session's measure from the log file's last `keep` bytes.
/// AURIX 0.4.34: a smooth pace that holds (`smooth pace:` lines): the title's frames a second it
/// holds them to, and the next faster pace it could not keep.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pace {
    title: f64,
    faster: f64,
}

impl Pace {
    /// What a window at `fps` says of the card, against what it shows: a window held to the pace
    /// shows the pace, and the card keeps more, short of the faster pace (the middle of the two,
    /// as a ratio). At 75 Hz an RX 5700 XT at 22 a second is held to 18.75, and its sessions read
    /// as 18.75: the estimate fell by a sixth with the pace on (2026-12-26).
    fn card(self, fps: f64) -> f64 {
        if self.faster > self.title && (fps - self.title).abs() <= self.title * 0.04 {
            (self.title * self.faster).sqrt() / fps.max(1e-6)
        } else {
            1.0
        }
    }
}

/// The pace a `smooth pace:` line sets: `Some(Some(_))` one that holds, `Some(None)` none, `None`
/// not such a line (or one that leaves the pace as it was).
fn pace_in(line: &str) -> Option<Option<Pace>> {
    const KEY: &str = "smooth pace: ";
    let at = line.find(KEY)? + KEY.len();
    let rest = &line[at..];
    if rest.starts_with("none") {
        return Some(None);
    }
    let shown = rest.split(' ').next()?.parse::<f64>().ok()?;
    if !rest.contains(" frames a second on the screen") {
        return None;
    }
    let title = number_after(rest, "the title's frames ").unwrap_or(shown);
    let hz = number_after(rest, "the screen at ")?;
    if shown <= 0.0 || title <= 0.0 || hz <= 0.0 {
        return Some(None);
    }
    let k = (hz / shown).round();
    // At most a third faster: from 25 the next pace is 37.5, and with frame generation every step of the screen
    // doubles the title's; the card is not read as halfway to them.
    let faster = if k > 1.0 { (hz / (k - 1.0) * title / shown).min(title * 4.0 / 3.0) } else { title };
    Some(Some(Pace { title, faster }))
}

/// Whether the line says the game changed how it draws in F10 (the upscaler, frame generation).
fn changed_in_game(line: &str) -> bool {
    line.contains("the settings' choice taken") || line.contains("frame generation: on") || line.contains("frame generation: off")
}

pub fn read_log(path: &std::path::Path, warmup: f64, keep: u64) -> Option<Measure> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    if len > keep {
        f.seek(SeekFrom::Start(len - keep)).ok()?;
    }
    let mut bytes = Vec::new();
    f.read_to_end(&mut bytes).ok()?;
    parse(&String::from_utf8_lossy(&bytes), warmup)
}

/// The levels below the texture detail picked that the layer took the streamed textures to by
/// itself in the session of the log at `path`, the card's memory full for some seconds (its
/// "card memory: full ... Streamed textures are now N levels below" lines, the most of them);
/// 0 when none. The whole log is read, a line at a time: the drop is said once, early.
pub fn textures_dropped(path: &std::path::Path) -> u32 {
    use std::io::BufRead;
    let Ok(f) = std::fs::File::open(path) else { return 0 };
    std::io::BufReader::new(f)
        .split(b'\n')
        .map_while(Result::ok)
        .filter_map(|line| dropped_in(&plain(&String::from_utf8_lossy(&line))))
        .max()
        .unwrap_or(0)
}

/// The levels a "card memory: full" line says the streamed textures were taken to.
fn dropped_in(line: &str) -> Option<u32> {
    const KEY: &str = "Streamed textures are now ";
    let at = line.find(KEY)? + KEY.len();
    let rest = &line[at..];
    let end = rest.find(|c: char| !c.is_ascii_digit())?;
    rest[..end].parse().ok().filter(|n| *n > 0)
}

/// The last session's measure as kept in `launcher.ini` (`perf_last`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Last {
    pub fps: f64,
    pub low: Option<f64>,
    pub minutes: f64,
    /// [`cost`] of the settings it was played with.
    pub cost: f64,
    pub gpu: String,
    /// When the log was written (seconds since 1970), so that one log is read once.
    pub stamp: u64,
    /// The levels the layer took off the streamed textures by itself that session, the card's
    /// memory full ([`textures_dropped`]); 0 when none.
    pub dropped: u32,
}

/// AURIX 0.4.29: the version of how `perf_last` is measured. A line of an earlier one is not
/// taken: it counted the menus' 60 frames a second in, and its cost had DLSS's native mode on a
/// card without NVIDIA's at eight times the others' (a session there made every other setting's
/// estimate eight times too high, and the other way round: "2 FPS" for the mode played at 23).
const LAST_VERSION: &str = "2";

impl Last {
    pub fn to_text(&self) -> String {
        let low = self.low.map_or(String::new(), |l| format!("{l:.1}"));
        format!(
            "v={LAST_VERSION};fps={:.1};low={low};min={:.0};cost={:.3};stamp={};drop={};gpu={}",
            self.fps,
            self.minutes,
            self.cost,
            self.stamp,
            self.dropped,
            self.gpu.replace(';', ",")
        )
    }

    pub fn from_text(text: &str) -> Option<Last> {
        let mut l = Last::default();
        let mut version = false;
        for piece in text.split(';') {
            let Some((k, v)) = piece.split_once('=') else { continue };
            match k.trim() {
                "v" => version = v.trim() == LAST_VERSION,
                "fps" => l.fps = v.parse().ok()?,
                "low" => l.low = v.parse().ok(),
                "min" => l.minutes = v.parse().unwrap_or(0.0),
                "cost" => l.cost = v.parse().ok()?,
                "stamp" => l.stamp = v.parse().unwrap_or(0),
                "drop" => l.dropped = v.parse().unwrap_or(0),
                "gpu" => l.gpu = v.trim().to_owned(),
                _ => {}
            }
        }
        (version && l.fps > 0.0 && l.cost > 0.0).then_some(l)
    }
}

/// The resolution the game draws at: the picked one, or the screen's.
pub fn output_size(s: &Settings, screen: (u32, u32)) -> (u32, u32) {
    s.get("resolution")
        .split_once('x')
        .and_then(|(w, h)| Some((w.trim().parse().ok()?, h.trim().parse().ok()?)))
        .filter(|&(w, h): &(u32, u32)| w > 0 && h > 0)
        .unwrap_or(if screen.0 > 0 && screen.1 > 0 { screen } else { (1920, 1080) })
}

/// The share of the output's width and height the game renders at before upscaling.
pub fn render_scale(upscaler: &str) -> f64 {
    match upscaler.rsplit(' ').next().unwrap_or("") {
        "quality" => 1.0 / 1.5,
        "balanced" => 1.0 / 1.7,
        "performance" => 0.5,
        _ => 1.0,
    }
}

fn percent(s: &Settings, key: &str, default: f64) -> f64 {
    s.get(key).trim_end_matches('%').trim().parse::<f64>().map_or(default, |v| v / 100.0)
}

/// Frame generation's multiplier (1 when off).
pub fn framegen_mult(s: &Settings) -> f64 {
    let v = s.get("frame_generation");
    if v == "off" || v.is_empty() {
        return 1.0;
    }
    v.rsplit(' ').next().and_then(|m| m.trim_end_matches('x').parse::<f64>().ok()).unwrap_or(1.0)
}

/// How long a frame takes with these settings, relative to AURIX's own defaults at 1080p on the
/// same PC (1.0). Rough weights: most of the GPU's time grows with the pixels drawn, the world's
/// distance and density weigh on both the GPU and the processor.
pub fn cost(s: &Settings, screen: (u32, u32), threads: usize) -> f64 {
    let (w, h) = output_size(s, screen);
    let scale = render_scale(s.get("upscaler"));
    let pixels = f64::from(w) * f64::from(h) * scale * scale / 2_073_600.0;
    let mut c = 0.45 + 0.55 * pixels;
    let up = s.get("upscaler");
    if up.starts_with("fsr ") {
        c += 0.03;
    } else if up.starts_with("xess ") {
        // XeSS's DP4a path on cards without XMX: heavier than FSR.
        c += 0.06;
    } else if up.starts_with("dlss ") {
        // HelixSR's DLSS on a card without Tensor Cores: Quality ran at FSR Balanced's frame rate
        // on the RX 5700 XT. AURIX 0.4.29: its native (DLAA, preset M) too is as FSR's native now,
        // not 300 to 400 ms a frame as an earlier HelixSR was: 22 to 25 frames a second against
        // FSR native's 20 to 28 in the same streets (RX 5700 XT, 20/12/2026). At eight times the
        // others' cost it showed "2 FPS" for a mode that played at 23.
        c += 0.03;
    }
    if s.get("console") == "series-x" {
        c *= 1.12;
    }
    let draw = percent(s, "draw_scale", 0.6);
    c *= 0.82 + 0.3 * draw;
    let density = (percent(s, "crowd_density", 0.5) + percent(s, "traffic_density", 0.5)) / 2.0;
    c *= 0.9 + 0.2 * density;
    c *= match s.get("mesh_batch") {
        "64" => 1.04,
        "32" => 1.08,
        _ => 1.0,
    };
    c *= match s.get("texture_detail") {
        "full" => 1.03,
        "2 levels down" => 0.98,
        _ => 1.0,
    };
    if threads > 0 && threads < 8 {
        c *= 1.2;
    } else if threads > 0 && threads < 12 {
        c *= 1.08;
    }
    c
}

/// The card's speed against an RX 5700 XT (1.0) in this game under the layer; `None` for a card
/// not known. Rough, from public benchmarks of these cards; an estimate is calibrated by the
/// player's own session as soon as there is one.
pub fn gpu_speed(name: &str) -> Option<f64> {
    let n = name.to_ascii_lowercase();
    const TABLE: &[(&str, f64)] = &[
        ("9070 xt", 2.3),
        ("9070 gre", 1.8),
        ("9070", 2.05),
        ("9060 xt", 1.4),
        ("9060", 1.2),
        ("7900 xtx", 2.4),
        ("7900 xt", 2.1),
        ("7900 gre", 1.8),
        ("7800 xt", 1.7),
        ("7700 xt", 1.45),
        ("7600 xt", 1.1),
        ("7600", 1.05),
        ("6950 xt", 2.0),
        ("6900 xt", 1.9),
        ("6800 xt", 1.8),
        ("6800", 1.6),
        ("6750 xt", 1.35),
        ("6700 xt", 1.3),
        ("6700", 1.15),
        ("6650 xt", 1.1),
        ("6600 xt", 1.05),
        ("6600", 0.92),
        ("6500 xt", 0.45),
        ("6400", 0.33),
        ("5700 xt", 1.0),
        ("5700", 0.9),
        ("5600 xt", 0.82),
        ("5600", 0.75),
        ("5500 xt", 0.58),
        ("5500", 0.5),
        ("5300", 0.45),
        ("radeon vii", 0.95),
        ("vega 64", 0.72),
        ("vega 56", 0.65),
        ("b570", 1.0),
        ("b580", 1.15),
        ("5090", 3.6),
        ("5080", 2.7),
        ("5070 ti", 2.4),
        ("5070", 1.95),
        ("5060 ti", 1.5),
        ("5060", 1.3),
        ("590", 0.55),
        ("580", 0.5),
        ("570", 0.44),
        ("4090", 3.0),
        ("4080", 2.4),
        ("4070 ti", 1.9),
        ("4070", 1.6),
        ("4060 ti", 1.25),
        ("4060", 1.1),
        ("3090", 2.0),
        ("3080", 1.8),
        ("3070", 1.4),
        ("3060 ti", 1.25),
        ("3060", 1.0),
        ("3050", 0.7),
        ("2080", 1.25),
        ("2070", 1.0),
        ("2060", 0.85),
        ("1660 super", 0.65),
        ("1660 ti", 0.65),
        ("1660", 0.58),
        ("1650", 0.42),
        ("1080 ti", 1.05),
        ("1080", 0.85),
        ("1070", 0.7),
        ("a770", 1.05),
        ("a750", 0.95),
    ];
    TABLE.iter().find(|(k, _)| n.contains(k)).map(|&(_, v)| v)
}

/// The frame rate of an RX 5700 XT with AURIX's defaults at 1080p (cost 1.0), outside, from
/// the reports so far. Only a starting point: a played session replaces it.
const REF_FPS: f64 = 24.0;

/// AURIX 0.4.33: the sharpest of the upscaler's modes, none sharper than `most`, that a card of `speed` keeps smooth at
/// this size with this world. An RX 5700 XT aims at its frame rate at FSR quality in 1080p; what a faster card has more, and a
/// slower one less, is shared between the picture and the frames. Its memory alone chose the mode: an RX 7600 XT of 16 GB was given
/// native at 1440p, which is 18 frames a second there.
pub fn upscaler_for(speed: f64, most: &str, size: (u32, u32), world: [u32; 3]) -> String {
    const MODES: [&str; 4] = ["native", "quality", "balanced", "performance"];
    let Some((maker, mode)) = most.split_once(' ') else { return most.to_owned() };
    let from = MODES.iter().position(|m| *m == mode).unwrap_or(0);
    let want = 29.0 * speed.sqrt();
    let mut s = Settings::default();
    s.set("resolution", format!("{}x{}", size.0, size.1));
    for (key, v) in ["draw_scale", "crowd_density", "traffic_density"].into_iter().zip(world) {
        s.set(key, format!("{v}%"));
    }
    for mode in &MODES[from..] {
        s.set("upscaler", format!("{maker} {mode}"));
        if REF_FPS * speed / cost(&s, size, 0) >= want {
            return format!("{maker} {mode}");
        }
    }
    format!("{maker} performance")
}

/// The frame rate expected with these settings.
#[derive(Clone, Debug, PartialEq)]
pub struct Estimate {
    /// The game's own frames per second, a range.
    pub lo: f64,
    pub hi: f64,
    /// Frame generation's multiplier on what reaches the screen (1 when off).
    pub mult: f64,
    /// From the player's last session on this card (true) or from the card's model.
    pub calibrated: bool,
    /// The game's frame-rate limit that cuts the range (`frame_rate`), if it does.
    pub capped: Option<f64>,
}

impl Estimate {
    /// What reaches the screen, with frame generation (a little of the game's frames goes to it).
    pub fn shown(&self) -> (f64, f64) {
        if self.mult > 1.0 { (self.lo * 0.92 * self.mult, self.hi * 0.92 * self.mult) } else { (self.lo, self.hi) }
    }

    /// The middle of the game's range.
    #[cfg(test)]
    pub fn mid(&self) -> f64 {
        (self.lo + self.hi) / 2.0
    }
}

/// The frame rate expected with these settings on this card: from the player's last session on
/// it when there is one (its frame rate times the change in cost), else from the card's model.
pub fn estimate(s: &Settings, gpu: &str, vram_gb: f64, screen: (u32, u32), threads: usize, last: Option<&Last>) -> Option<Estimate> {
    let mut now = cost(s, screen, threads);
    let fit = vram_fit(s, vram_gb, screen, crate::system::ray_tracing_card(gpu));
    if fit.verdict == Verdict::Over {
        // Textures spilled into the PC's memory: slower, and uneven.
        now *= 1.3;
    }
    let (point, calibrated) = match last.filter(|l| !gpu.is_empty() && l.gpu == gpu && l.minutes >= 1.0) {
        Some(l) => (l.fps * l.cost / now, true),
        None => (REF_FPS * gpu_speed(gpu)? / now, false),
    };
    let spread = if calibrated { 0.08 } else { 0.14 };
    let (mut lo, mut hi) = (point * (1.0 - spread), point * (1.0 + spread));
    let cap: f64 = s.get("frame_rate").parse().unwrap_or(0.0);
    let mut capped = None;
    if cap > 0.0 && hi > cap {
        hi = cap;
        lo = lo.min(cap);
        capped = Some(cap);
    }
    Some(Estimate { lo, hi, mult: framegen_mult(s), calibrated, capped })
}

/// Where the settings stand against the card's video memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Fits,
    Tight,
    Over,
    /// The card's memory is not known yet.
    Unknown,
}

/// The video memory the settings need, piece by piece (text key, GB).
#[derive(Clone, Debug, PartialEq)]
pub struct Fit {
    pub pieces: Vec<(&'static str, f64)>,
    pub total: f64,
    /// 88% of the card's memory: what the game can count on.
    pub budget: f64,
    pub vram: f64,
    pub verdict: Verdict,
}

/// The video memory ray tracing holds while the game runs ([`vram_fit`]).
const RT_GB: f64 = 0.7;

/// Within this much of the budget is tight.
const TIGHT_GB: f64 = 0.55;

/// The output's own cost above 1080p (up to 0.5 GB at 1440p, then 0.6 GB per 4.6 MP).
fn output_cost(w: u32, h: u32) -> f64 {
    let px = f64::from(w) * f64::from(h);
    if px <= 3_686_400.0 { (px - 2_073_600.0).max(0.0) * 0.5 / 1_612_800.0 } else { 0.5 + (px - 3_686_400.0) * 0.6 / 4_608_000.0 }
}

/// The settings' video memory, piece by piece, against 88% of `vram_gb`; `rt`: the card traces rays (its structures
/// are counted while the option is on).
pub fn vram_fit(s: &Settings, vram_gb: f64, screen: (u32, u32), rt: bool) -> Fit {
    let mut pieces = Vec::new();
    pieces.push(("fit_game", if s.get("console") == "series-x" { 2.05 } else { 1.85 }));
    let detail: f64 = match s.get("texture_detail") {
        "full" => 3.2,
        "2 levels down" => 1.0,
        _ => 1.8,
    };
    let textures = s.get("stream_budget").parse::<f64>().map_or(detail, |mb| detail.min(mb / 1024.0));
    pieces.push(("fit_textures", textures));
    let (w, h) = output_size(s, screen);
    let scale = render_scale(s.get("upscaler"));
    let render = 0.3 * f64::from(w) * f64::from(h) * scale * scale / 2_073_600.0;
    pieces.push(("fit_screen", render + output_cost(w, h)));
    let world = 0.5 * percent(s, "draw_scale", 0.6) + 0.2 * (percent(s, "crowd_density", 0.5) + percent(s, "traffic_density", 0.5)) / 2.0;
    pieces.push(("fit_world", world));
    // AURIX 0.4.21: the layer's own account, measured on an RX 5700 XT of 8 GB at the menu (1.57 GB,
    // of it 0.36 the textures': the alias pool 0.87, the fed heap and the copies the rest). At 0.45
    // the estimate said "fits" for settings that held 6.9 GB of a 6.6 GB budget and moved 1.1 GB more
    // to the PC's memory for a whole session.
    pieces.push(("fit_layer", 1.2));
    let up = s.get("upscaler");
    let upscaler = if up.starts_with("fsr ") {
        0.1
    } else if up.starts_with("xess ") || up.starts_with("dlss ") {
        0.2
    } else {
        0.0
    };
    if upscaler > 0.0 {
        pieces.push(("fit_upscaler", upscaler));
    }
    let fg = match framegen_mult(s) as u32 {
        2 => 0.45,
        3 => 0.6,
        4 => 0.75,
        _ => 0.0,
    };
    if fg > 0.0 {
        pieces.push(("fit_framegen", fg));
    }
    // AURIX 0.4.34: the ray-tracing structures and the triangles' positions they are built from, measured at 0.66 to
    // 0.77 GB on an RX 7600 of 8 GB in the city (FSR quality, textures a level down), where the estimate had said "fits"
    // for settings that filled its 6.76 GB budget and moved 1.15 GB to the PC's memory.
    if rt && s.get("ray_tracing") != "off" {
        pieces.push(("fit_raytracing", RT_GB));
    }
    let total: f64 = pieces.iter().map(|p| p.1).sum();
    let budget = vram_gb * 0.88;
    let verdict = if vram_gb <= 0.0 {
        Verdict::Unknown
    } else if total >= budget {
        Verdict::Over
    } else if total + TIGHT_GB >= budget {
        Verdict::Tight
    } else {
        Verdict::Fits
    };
    Fit { pieces, total, budget, vram: vram_gb, verdict }
}

/// The changes, in order, that bring settings over the card's memory back inside it: frame
/// generation off, lighter textures, Series S, a shorter distance, then FSR's quality mode; and
/// where that is not enough, the performance mode and the lightest world AURIX suggests.
/// Each as (key, new value, old value); none when it already fits.
pub fn trim_to_fit(s: &Settings, vram_gb: f64, screen: (u32, u32), rt: bool) -> Vec<(&'static str, String, String)> {
    fn over(v: &str, most: u32) -> bool {
        v.trim_end_matches('%').parse::<u32>().is_ok_and(|n| n > most)
    }
    let mut t = s.clone();
    let mut out = Vec::new();
    type Step = (&'static str, fn(&str) -> Option<&'static str>);
    let steps: [Step; 11] = [
        ("frame_generation", |v| (v != "off").then_some("off")),
        ("texture_detail", |v| match v {
            "full" => Some("1 level down"),
            "1 level down" => Some("2 levels down"),
            _ => None,
        }),
        ("texture_detail", |v| (v == "1 level down").then_some("2 levels down")),
        ("console", |v| (v == "series-x").then_some("series-s")),
        ("draw_scale", |v| match v {
            "100%" | "80%" | "75%" => Some("60%"),
            "60%" => Some("50%"),
            _ => None,
        }),
        ("stream_budget", |v| (v == "default").then_some("2000")),
        ("upscaler", |v| matches!(v, "game native" | "game taa" | "fsr native").then_some("fsr quality")),
        // AURIX 0.4.32: what a card under 5 GB still has to give.
        ("upscaler", |v| match v {
            "fsr quality" | "fsr balanced" => Some("fsr performance"),
            "dlss quality" | "dlss balanced" => Some("dlss performance"),
            "xess quality" | "xess balanced" => Some("xess performance"),
            _ => None,
        }),
        ("draw_scale", |v| over(v, 40).then_some("40%")),
        ("crowd_density", |v| over(v, 25).then_some("25%")),
        ("traffic_density", |v| over(v, 25).then_some("25%")),
    ];
    for (key, next) in steps {
        if vram_fit(&t, vram_gb, screen, rt).verdict != Verdict::Over {
            break;
        }
        let old = t.get(key).to_owned();
        if let Some(new) = next(&old) {
            t.set(key, new);
            match out.iter_mut().find(|(k, _, _): &&mut (&str, String, String)| *k == key) {
                Some(entry) => entry.1 = new.to_owned(),
                None => out.push((key, new.to_owned(), old)),
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "\
2026-12-16T12:00:05Z  INFO aurix_gpu::host: times between presents over 120 frames: shortest 30.1 ms, median 41.0, 95th percentile 55.0, 99th 70.0, longest 90.0; change from one to the next: median 2.0 ms, 95th percentile 9.0, largest 20.0
2026-12-16T12:00:05Z  INFO aurix_gpu::host: 24.0 fps, 41.7 ms/frame (5.0 ms preparing: copies 1.0 ms 2.0 MB; 30.0 ms on the GPU; 0.1 ms copying back 0.0 MB), 3000 draws/frame; dropped per frame: 0 without a host pipeline (0 being made), 0 indirect executions; fps window 120 frames in 5000.000 ms
\u{1b}[2m2026-12-16T12:00:10Z\u{1b}[0m \u{1b}[32m INFO\u{1b}[0m aurix_gpu::host: times between presents over 150 frames: shortest 25.0 ms, median 33.0, 95th percentile 40.0, 99th 50.0, longest 60.0; change
\u{1b}[2m2026-12-16T12:00:10Z\u{1b}[0m \u{1b}[32m INFO\u{1b}[0m aurix_gpu::host: 30.0 fps, 33.3 ms/frame (x), 3100 draws/frame; dropped per frame: 0 without a host pipeline (0 being made), 0 indirect executions; fps window 150 frames in 5000.000 ms
";

    #[test]
    fn the_logs_windows_give_the_sessions_frame_rate() {
        let all = parse(LOG, 0.0).unwrap();
        assert!((all.fps - 27.0).abs() < 1e-9, "{}", all.fps);
        assert_eq!(all.last, Some(30.0));
        assert_eq!(all.recent, vec![24.0, 30.0]);
        assert!((all.seconds - 10.0).abs() < 1e-9);
        // The two lows: 1000/70 and 1000/50; the median of two is the upper one.
        assert!((all.low.unwrap() - 20.0).abs() < 1e-9);
        // The first five seconds left out.
        let warm = parse(LOG, 5.0).unwrap();
        assert!((warm.fps - 30.0).abs() < 1e-9);
        assert!(parse("nothing here", 0.0).is_none());
    }

    #[test]
    fn a_held_pace_and_a_change_in_f10_do_not_read_as_a_slower_card() {
        let w = |t: &str, fps: f64| format!("{t}  INFO aurix_gpu::host: {fps:.1} fps, {:.1} ms/frame (x), 5000 draws/frame; dropped per frame: 0 without a host pipeline (0 being made), 0 indirect executions; fps window {} frames in 5000.000 ms\n", 1e3 / fps, fps * 5.0);
        let pace = |t: &str, shown: f64, title: f64| format!("{t}  INFO aurix_gpu::pacer: smooth pace: {shown:.1} frames a second on the screen (the title's frames {title:.1} a second), the screen at 75 Hz, the card keeping about 30 (auto)\n");
        // Held to 18.75 at 75 Hz: the card keeps between 18.75 and 25.
        let mut log = pace("2026-12-26T10:00:00Z", 18.75, 18.75);
        for _ in 0..4 {
            log += &w("2026-12-26T10:00:05Z", 18.75);
        }
        let m = parse(&log, 0.0).unwrap();
        assert!((m.fps - (18.75f64 * 25.0).sqrt()).abs() < 0.05, "{}", m.fps);
        // No pace: as read.
        log += "2026-12-26T10:00:30Z  INFO aurix_gpu::pacer: smooth pace: none, too slow to pace on the screen (the title's frames 0.0 a second)\n";
        log += &w("2026-12-26T10:00:35Z", 15.0);
        // Frame generation 2x at 37.5 on the screen, the title's 18.75: the same.
        log += "2026-12-26T10:00:40Z  INFO aurix_gpu::dlssfg: FSR frame generation: on, 1 generated to each frame of the title (2x)\n";
        log += &pace("2026-12-26T10:00:41Z", 37.5, 18.75);
        for _ in 0..3 {
            log += &w("2026-12-26T10:00:45Z", 18.75);
        }
        let m = parse(&log, 0.0).unwrap();
        assert!((m.seconds - 15.0).abs() < 1e-9, "only what followed the change: {}", m.seconds);
        assert!((m.fps - (18.75f64 * 25.0).sqrt()).abs() < 0.05, "{}", m.fps);
        // Away from the pace (the card fell short of it): as read.
        log += &w("2026-12-26T10:01:00Z", 14.0);
        let m = parse(&log, 0.0).unwrap();
        assert!(m.fps < 21.0);
    }

    #[test]
    fn the_last_session_keeps_in_one_line() {
        let l = Last { fps: 24.25, low: Some(17.0), minutes: 42.0, cost: 1.0, gpu: "AMD Radeon RX 5700 XT".into(), stamp: 7, dropped: 2 };
        let back = Last::from_text(&l.to_text()).unwrap();
        assert!((back.fps - 24.3).abs() < 0.01 || (back.fps - 24.2).abs() < 0.01);
        assert_eq!(back.gpu, l.gpu);
        assert_eq!(back.stamp, 7);
        assert_eq!(back.dropped, 2);
        assert!(Last::from_text("").is_none());
        // A line with no drop: none.
        assert_eq!(Last::from_text("v=2;fps=30.0;low=;min=5;cost=1.000;stamp=3;gpu=x").unwrap().dropped, 0);
        // A line kept by an earlier version (menus counted in, DLSS native at eight times): not taken.
        assert!(Last::from_text("fps=14.7;low=3.6;min=2;cost=1.030;stamp=1797365754;gpu=AMD Radeon RX 5700 XT").is_none());
        assert!(Last::from_text("v=1;fps=30.0;low=;min=5;cost=1.000;stamp=3;gpu=x").is_none());
    }

    /// AURIX's own layer's lines (no `fps window`), as an RX 5700 XT's session wrote them: two
    /// windows of the title's menu and one of its loading screen at 60, then the street.
    const AURIX_LOG: &str = "\
2026-12-20T21:25:28.0Z  INFO aurix_gpu::host: times between presents over 301 frames: shortest 15.0 ms, median 16.6, 95th percentile 18.3, 99th 20.0, longest 40.0; change from one to the next: median 0.7 ms
2026-12-20T21:25:28.0Z  INFO aurix_gpu::host: 60.0 fps, 16.7 ms/frame (0.1 ms preparing: copies 0.0 ms 0.0 MB; 0.0 ms on the GPU; 0.0 ms copying back 0.0 MB), 4 draws/frame; dropped per frame: 0 without a host pipeline (0 being made), 0 indirect executions
2026-12-20T21:25:33.0Z  INFO aurix_gpu::host: times between presents over 300 frames: shortest 15.0 ms, median 16.6, 95th percentile 18.3, 99th 20.0, longest 40.0; change from one to the next: median 0.7 ms
2026-12-20T21:25:33.0Z  INFO aurix_gpu::host: 60.0 fps, 16.7 ms/frame (0.1 ms preparing: copies 0.0 ms 0.0 MB; 0.0 ms on the GPU; 0.0 ms copying back 0.0 MB), 11 draws/frame; dropped per frame: 0 without a host pipeline (0 being made), 0 indirect executions
2026-12-20T21:25:38.0Z  INFO aurix_gpu::host: times between presents over 300 frames: shortest 15.0 ms, median 16.6, 95th percentile 18.3, 99th 25.0, longest 40.0; change from one to the next: median 0.7 ms
2026-12-20T21:25:38.0Z  INFO aurix_gpu::host: 60.0 fps, 16.7 ms/frame (0.1 ms preparing: copies 0.0 ms 0.0 MB; 0.0 ms on the GPU; 0.0 ms copying back 0.0 MB), 16 draws/frame; dropped per frame: 0 without a host pipeline (0 being made), 0 indirect executions
2026-12-20T21:26:03.0Z  INFO aurix_gpu::host: times between presents over 120 frames: shortest 30.0 ms, median 41.0, 95th percentile 55.0, 99th 80.0, longest 90.0; change from one to the next: median 2.0 ms
\u{1b}[2m2026-12-20T21:26:03.0Z\u{1b}[0m \u{1b}[32m INFO\u{1b}[0m aurix_gpu::host: 24.0 fps, 41.7 ms/frame (6.7 ms preparing: copies 0.1 ms 0.3 MB; 0.0 ms on the GPU; 0.1 ms copying back 0.0 MB), 4654 draws/frame; dropped per frame: 5 without a host pipeline (0 being made), 748 indirect executions; depth twins per frame (AURIX_TWIN_KEEP): copies 19.4 made, 2.0 left out
2026-12-20T21:26:08.0Z  INFO aurix_gpu::host: times between presents over 100 frames: shortest 30.0 ms, median 50.0, 95th percentile 60.0, 99th 100.0, longest 120.0; change from one to the next: median 2.0 ms
2026-12-20T21:26:08.0Z  INFO aurix_gpu::host: 20.0 fps, 50.0 ms/frame (7.1 ms preparing: copies 0.1 ms 0.3 MB; 0.0 ms on the GPU; 0.1 ms copying back 0.0 MB), 7673 draws/frame; dropped per frame: 5 without a host pipeline (0 being made), 742 indirect executions
";

    #[test]
    fn aurix_s_own_lines_give_the_frame_rate_of_play_without_the_menus() {
        let m = parse(AURIX_LOG, 0.0).unwrap();
        // The street's two windows alone: 220 frames over 10 seconds.
        assert!((m.fps - 22.0).abs() < 1e-9, "{}", m.fps);
        assert!((m.seconds - 10.0).abs() < 1e-9, "{}", m.seconds);
        // Their lows alone (1000/80 and 1000/100; the median of two is the upper one), not the menu's.
        assert!((m.low.unwrap() - 12.5).abs() < 1e-9, "{:?}", m.low);
        // Live: the last window, and every window on its line (menus too).
        assert_eq!((m.last, m.recent.len()), (Some(20.0), 5));
        // The first five seconds of play left out: the street's second window.
        assert!((parse(AURIX_LOG, 5.0).unwrap().fps - 20.0).abs() < 1e-9);
        // Only the menu: its frame rate live, but no time played to keep as a session.
        let menu: String = AURIX_LOG.lines().take(6).map(|l| format!("{l}\n")).collect();
        let only = parse(&menu, 30.0).unwrap();
        assert_eq!((only.last, only.seconds), (Some(60.0), 0.0));
        // A frame line with no presents' line before it: five seconds' worth.
        let lone = "x host: 30.0 fps, 33.3 ms/frame (1 ms), 5000 draws/frame; dropped per frame: 0\n";
        let l = parse(lone, 0.0).unwrap();
        assert!((l.fps - 30.0).abs() < 1e-9 && (l.seconds - 5.0).abs() < 1e-9);
    }

    #[test]
    fn dlss_native_costs_as_the_other_upscalers_native() {
        let mut s = Settings::default();
        s.set("upscaler", "dlss native");
        let dlss = cost(&s, (1920, 1080), 16);
        s.set("upscaler", "fsr native");
        let fsr = cost(&s, (1920, 1080), 16);
        assert!((dlss - fsr).abs() < 0.05, "{dlss} {fsr}");
        // A session at 23 played with DLSS native estimates its own settings at 23, not 2.
        s.set("upscaler", "dlss native");
        let last = Last { fps: 23.0, low: None, minutes: 10.0, cost: dlss, gpu: "AMD Radeon RX 5700 XT".into(), stamp: 0, dropped: 0 };
        let e = estimate(&s, "AMD Radeon RX 5700 XT", 7.96, (1920, 1080), 16, Some(&last)).unwrap();
        assert!((e.mid() - 23.0).abs() < 1e-9, "{e:?}");
    }

    #[test]
    fn the_logs_full_card_lines_give_the_textures_dropped() {
        let line = "\u{1b}[33m WARN\u{1b}[0m aurix_gpu::cardmem: card memory: full, 4100 MB in use of a budget of 3900 MB for 5 s: the system moves what is past the budget to the PC's memory and the card's frames take many times longer. Streamed textures are now 2 levels below the title's choice, for this run";
        assert_eq!(dropped_in(&plain(line)), Some(2));
        assert_eq!(dropped_in("card memory: full, 1 MB: nothing is taken off by the layer"), None);
        let dir = std::env::temp_dir().join(format!("aurix-drop-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("play.log");
        std::fs::write(&log, format!("{LOG}{}\n{}\n", line.replace("now 2", "now 1"), line)).unwrap();
        assert_eq!(textures_dropped(&log), 2);
        std::fs::write(&log, LOG).unwrap();
        assert_eq!(textures_dropped(&log), 0);
        assert_eq!(textures_dropped(&dir.join("missing.log")), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_defaults_cost_one_and_fit_an_eight_gb_card() {
        let s = Settings::default();
        let c = cost(&s, (1920, 1080), 16);
        assert!((c - 1.0).abs() < 1e-9, "{c}");
        let fit = vram_fit(&s, 8.0, (1920, 1080), false);
        assert_eq!(fit.verdict, Verdict::Fits, "{fit:?}");
        let e = estimate(&s, "AMD Radeon RX 5700 XT", 8.0, (1920, 1080), 16, None).unwrap();
        assert!(e.lo < REF_FPS && e.hi > REF_FPS && !e.calibrated);
        assert!(estimate(&s, "Some Unknown Card", 8.0, (1920, 1080), 16, None).is_none());
    }

    #[test]
    fn a_session_on_the_same_card_calibrates_the_estimate() {
        let mut s = Settings::default();
        let last = Last { fps: 30.0, low: None, minutes: 10.0, cost: 1.0, gpu: "RX 5700 XT".into(), stamp: 0, dropped: 0 };
        let e = estimate(&s, "RX 5700 XT", 8.0, (1920, 1080), 16, Some(&last)).unwrap();
        assert!(e.calibrated && (e.mid() - 30.0).abs() < 1e-9);
        // FSR performance: fewer pixels, more frames.
        s.set("upscaler", "fsr performance");
        let faster = estimate(&s, "RX 5700 XT", 8.0, (1920, 1080), 16, Some(&last)).unwrap();
        assert!(faster.mid() > 30.0);
        // Frame generation doubles what reaches the screen, less its own cost.
        s.set("frame_generation", "fsr 2x");
        let fg = estimate(&s, "RX 5700 XT", 8.0, (1920, 1080), 16, Some(&last)).unwrap();
        assert_eq!(fg.mult, 2.0);
        assert!(fg.shown().0 > fg.lo * 1.8);
        // Another card's session is not this one's.
        assert!(!estimate(&s, "RX 5600 XT", 6.0, (1920, 1080), 16, Some(&last)).unwrap().calibrated);
    }

    #[test]
    fn the_frame_rate_limit_cuts_the_range() {
        let mut s = Settings::default();
        s.set("frame_rate", "30");
        let last = Last { fps: 40.0, low: None, minutes: 10.0, cost: 1.0, gpu: "X".into(), stamp: 0, dropped: 0 };
        let e = estimate(&s, "X", 8.0, (1920, 1080), 16, Some(&last)).unwrap();
        assert_eq!(e.hi, 30.0);
        assert_eq!(e.capped, Some(30.0));
    }

    #[test]
    fn ray_tracing_is_counted_on_a_card_that_traces() {
        let s = Settings::default();
        let without = vram_fit(&s, 8.0, (1920, 1080), false);
        let with = vram_fit(&s, 8.0, (1920, 1080), true);
        assert!((with.total - without.total - RT_GB).abs() < 1e-9, "{with:?}");
        assert!(with.pieces.iter().any(|p| p.0 == "fit_raytracing"));
        // Turned off in the launcher: no structures are made.
        let mut off = s.clone();
        off.set("ray_tracing", "off");
        assert!((vram_fit(&off, 8.0, (1920, 1080), true).total - without.total).abs() < 1e-9);
        assert!(crate::system::ray_tracing_card("AMD Radeon RX 7600") && crate::system::ray_tracing_card("AMD Radeon RX 6600"));
        assert!(!crate::system::ray_tracing_card("AMD Radeon RX 5700 XT") && !crate::system::ray_tracing_card("AMD Radeon RX 5500 XT"));
        assert!(!crate::system::ray_tracing_card("") && !crate::system::ray_tracing_card("?"));
    }

    #[test]
    fn heavy_settings_on_a_small_card_are_trimmed_until_they_fit() {
        let mut s = Settings::default();
        s.set("texture_detail", "full");
        s.set("frame_generation", "fsr 2x");
        s.set("console", "series-x");
        let fit = vram_fit(&s, 6.0, (1920, 1080), false);
        assert_eq!(fit.verdict, Verdict::Over, "{fit:?}");
        let trims = trim_to_fit(&s, 6.0, (1920, 1080), false);
        assert_eq!(trims[0], ("frame_generation", "off".to_owned(), "fsr 2x".to_owned()));
        let mut t = s.clone();
        for (k, v, _) in &trims {
            t.set(k, v.as_str());
        }
        assert_ne!(vram_fit(&t, 6.0, (1920, 1080), false).verdict, Verdict::Over);
        // A card of 4 GB gives all there is to give, and each only once.
        let trims = trim_to_fit(&s, 4.0, (1920, 1080), false);
        for (k, v) in [("frame_generation", "off"), ("texture_detail", "2 levels down"), ("console", "series-s"), ("draw_scale", "40%"), ("crowd_density", "25%"), ("traffic_density", "25%")] {
            assert_eq!(trims.iter().filter(|t| t.0 == k).map(|t| t.1.as_str()).collect::<Vec<_>>(), [v], "{k}");
        }
        // Already fitting: nothing to trim.
        assert!(trim_to_fit(&Settings::default(), 8.0, (1920, 1080), false).is_empty());
    }
}
