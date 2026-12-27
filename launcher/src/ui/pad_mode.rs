//! AURIX 0.4.32: the launcher's version for a pad, opened and left by its middle button pressed twice: the pad known, its
//! picture, name and battery, the symbol coming together, and then a page made for it, on the whole screen or in the
//! window: tabs by the shoulders, each with its colours, large rows whose value the left and right ways change, what each
//! one does beside them. Only what a pad is good for: the settings and PLAY; what needs folders or typing stays in the
//! usual version. While the game runs it opens without a sound or a picture. The Advanced page's switch turns all of it
//! off, and then no pad is looked at.

use super::chrome::{SPLASH_SECS, SYMBOL, SYMBOL_BOX, smooth};
use super::pad_art::{Pictures, battery_mark, battery_w, pad_cap, phase_ink, phase_word};
use super::pages::{MODES, framegen_note, upscaler_note};
use super::widgets::*;
use super::*;
use crate::pad::{Key, Make, Shown};
use crate::sound::{self, Cue, LOCKS, WHOLE};

/// Its tabs' titles, their signs and their two colours.
const TABS: [(&str, &str); 5] = [("pad_home", "\u{E80F}"), ("tab_display", "\u{E7F4}"), ("tab_upscaling", "\u{E740}"), ("tab_quality", "\u{EB9F}"), ("tab_controls", "\u{E7FC}")];
type Tones = [Color32; 2];
const RED: Tones = [Color32::from_rgb(237, 28, 46), Color32::from_rgb(255, 96, 62)];
const BLUE: Tones = [Color32::from_rgb(38, 108, 255), Color32::from_rgb(40, 196, 255)];
const VIOLET: Tones = [Color32::from_rgb(128, 70, 255), Color32::from_rgb(236, 78, 214)];
const GREEN: Tones = [Color32::from_rgb(8, 168, 118), Color32::from_rgb(112, 222, 96)];
const AMBER: Tones = [Color32::from_rgb(255, 122, 24), Color32::from_rgb(255, 200, 52)];
const STEEL: Tones = [Color32::from_rgb(84, 98, 128), Color32::from_rgb(150, 166, 196)];
const TONES: [Tones; 5] = [RED, BLUE, VIOLET, GREEN, AMBER];

/// How long the pad's card stays before the symbol comes, in seconds.
const CARD: f32 = 1.12;
/// How long a piece of the symbol flies before it locks.
const FLIGHT: f32 = 0.78;
/// When the page is shown, after the symbol or after the card alone; and how long that takes.
const REVEAL: [f32; 2] = [1.15, 3.75];
const REVEAL_LONG: f32 = 0.5;

/// Where the symbol is at the page's top, and how tall.
const MARK: egui::Vec2 = vec2(24.0, 46.0);
const MARK_H: f32 = 37.0;
const HINTS_H: f32 = 54.0;
const ROW_GAP: f32 = 8.0;
/// How far a picked row's light reaches past it.
const HALO: f32 = 12.0;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(super) enum Stage {
    #[default]
    Away,
    /// The presentation, since when (infinite: from this frame on), and whether with the symbol.
    Coming { since: f64, whole: bool },
    Here,
}

/// What a press asked for, done as the frame is drawn.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    Play,
    /// PLAY without its wait for the shaders.
    Now,
    /// The shaders made ready here; `true`: then the game.
    Prepare(bool),
    Cancel,
    Restart,
    Stop,
    Reco,
    Out,
}

impl Act {
    fn sign(self) -> &'static str {
        match self {
            Act::Play | Act::Now => "\u{E768}",
            Act::Prepare(_) => "\u{E9F5}",
            Act::Cancel => "\u{E711}",
            Act::Restart => "\u{E72C}",
            Act::Stop => "\u{E71A}",
            Act::Reco => "\u{E735}",
            Act::Out => "\u{E962}",
        }
    }

    fn tones(self) -> Tones {
        match self {
            Act::Play | Act::Now | Act::Prepare(_) | Act::Cancel | Act::Restart | Act::Stop => RED,
            Act::Reco => GREEN,
            Act::Out => STEEL,
        }
    }
}

#[derive(Default)]
pub(super) struct PadMode {
    pub(super) stage: Stage,
    tab: usize,
    /// The row picked in each tab, and in the first the tile picked last.
    at: [usize; TABS.len()],
    tile: usize,
    /// The choices of the row are open, at this one.
    list: Option<usize>,
    /// The row picked is to be scrolled to.
    show: bool,
    /// When the tab was opened, and when anything was last pressed.
    tab_at: f64,
    used_at: f64,
    act: Option<Act>,
    /// The symbol was shown once: the next time the card alone comes.
    seen: bool,
    /// It was opened while the game ran: the window stays as it is.
    quiet: bool,
    /// The window was asked to take the whole screen; the size it had as it was last asked, and when.
    full: bool,
    turning: Option<(egui::Vec2, f64)>,
    /// How large everything was in the usual version.
    zoom: Option<f32>,
    pictures: Pictures,
}

/// The first tab's first two are the buttons side by side, PLAY and what goes with it; the tiles come after them.
const TILES: usize = 2;

enum What {
    /// One of `values` of the setting `key` (`presets`: of the quick choices), `at` the one it has, `now` its name; `tips`,
    /// where there are, what each one is.
    Pick { key: &'static str, values: Vec<String>, labels: Vec<String>, at: Option<usize>, now: String, tips: Vec<String> },
    Do(Act),
}

struct Line {
    title: String,
    note: String,
    glyph: &'static str,
    tones: Tones,
    what: What,
}

/// A setting's sign.
fn sign_of(key: &str) -> &'static str {
    match key {
        "presets" => "\u{E9E9}",
        "pad_full" => "\u{E740}",
        "window_mode" => "\u{E737}",
        "resolution" => "\u{E7F4}",
        "frame_rate" => "\u{EC4A}",
        "smooth" => "\u{E9D9}",
        "exposure" => "\u{E706}",
        "lens_flares" => "\u{E735}",
        "interior_light" => "\u{EA80}",
        "upscaler" => "\u{E740}",
        "dlss_model" => "\u{E950}",
        "fsr_version" => "\u{E81C}",
        "sharpening" => "\u{E7B3}",
        "frame_generation" => "\u{E8B9}",
        "texture_detail" => "\u{EB9F}",
        "anisotropy" => "\u{E81E}",
        // AURIX 0.4.34: play (the menu at once) and brightness (the light).
        "skip_intro" => "\u{E768}",
        "ray_tracing" => "\u{E706}",
        "stream_budget" => "\u{E964}",
        "draw_scale" => "\u{E913}",
        "crowd_density" => "\u{E716}",
        "traffic_density" => "\u{E804}",
        "input" => "\u{E7FC}",
        "prompts" => "\u{E765}",
        "first_person" => "\u{E890}",
        "anti_lag" => "\u{E916}",
        "ds_triggers" => "\u{E945}",
        "pad_sound" => "\u{E767}",
        "pad_volume" => "\u{E995}",
        "glass" => "\u{E8A1}",
        "glass_see" => "\u{E793}",
        _ => "\u{E9E9}",
    }
}

/// A soft light around `mid`: brightest there, nothing at `radius`.
pub(super) fn glow(p: &egui::Painter, mid: egui::Pos2, radius: f32, color: Color32) {
    p.add(glow_mesh(mid, radius, color));
}

fn glow_mesh(mid: egui::Pos2, radius: f32, color: Color32) -> egui::Mesh {
    const N: u32 = 40;
    // How bright at which part of the way out: a curve, not a cone.
    const STEPS: [(f32, f32); 5] = [(0.0, 1.0), (0.22, 0.62), (0.45, 0.28), (0.72, 0.07), (1.0, 0.0)];
    let mut m = egui::Mesh::default();
    for (far, bright) in STEPS {
        for n in 0..N {
            let a = std::f32::consts::TAU * n as f32 / N as f32;
            m.colored_vertex(mid + vec2(a.cos(), a.sin()) * radius * far, color.gamma_multiply(bright));
        }
    }
    for ring in 0..STEPS.len() as u32 - 1 {
        for n in 0..N {
            let (a, b) = (ring * N + n, ring * N + (n + 1) % N);
            m.add_triangle(a, b, a + N);
            m.add_triangle(b, b + N, a + N);
        }
    }
    m
}

/// A ring of light, `thick` to each side of its line.
fn ring(p: &egui::Painter, mid: egui::Pos2, radius: f32, thick: f32, color: Color32) {
    const N: u32 = 72;
    let mut m = egui::Mesh::default();
    for (off, bright) in [(-thick, 0.0), (0.0, 1.0), (thick * 0.35, 0.0)] {
        for n in 0..N {
            let a = std::f32::consts::TAU * n as f32 / N as f32;
            m.colored_vertex(mid + vec2(a.cos(), a.sin()) * (radius + off).max(0.0), color.gamma_multiply(bright));
        }
    }
    for line in 0..2 {
        for n in 0..N {
            let (a, b) = (line * N + n, line * N + (n + 1) % N);
            m.add_triangle(a, b, a + N);
            m.add_triangle(b, b + N, a + N);
        }
    }
    p.add(m);
}

/// A slanted band from `top` to `low`, its upper left corner at `x`: `ink` above, `end` below.
fn slant(p: &egui::Painter, x: f32, wide: f32, top: f32, low: f32, ink: Color32, end: Color32) {
    p.add(slant_mesh(x, wide, [top, low], [ink, end]));
}

fn slant_mesh(x: f32, wide: f32, [top, low]: [f32; 2], [ink, end]: Tones) -> egui::Mesh {
    let lean = (low - top) * 0.372;
    let mut m = egui::Mesh::default();
    m.colored_vertex(pos2(x, top), ink);
    m.colored_vertex(pos2(x + wide, top), ink);
    m.colored_vertex(pos2(x + wide - lean, low), end);
    m.colored_vertex(pos2(x - lean, low), end);
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    m
}

/// A light `wide` across from `x`, slanted as [`slant`]: brightest in its middle, nothing at its sides.
fn sheen(x: f32, wide: f32, [top, low]: [f32; 2], k: f32) -> egui::Mesh {
    let lean = (low - top) * 0.372;
    let mut m = egui::Mesh::default();
    for (off, ink) in [(0.0, Color32::TRANSPARENT), (0.5, white_light(k)), (1.0, Color32::TRANSPARENT)] {
        m.colored_vertex(pos2(x + wide * off, top), ink);
        m.colored_vertex(pos2(x + wide * off - lean, low), ink);
    }
    for n in [0, 2] {
        m.add_triangle(n, n + 1, n + 2);
        m.add_triangle(n + 2, n + 1, n + 3);
    }
    m
}

/// What of `m` is inside a plate with round corners.
fn within(m: &egui::Mesh, r: Rect, round: f32) -> egui::Mesh {
    const N: usize = 8;
    let mids = [r.right_bottom() - vec2(round, round), r.left_bottom() + vec2(round, -round), r.left_top() + vec2(round, round), r.right_top() + vec2(-round, round)];
    let edge: Vec<egui::Pos2> = (0..4 * (N + 1))
        .map(|n| {
            let a = std::f32::consts::FRAC_PI_2 * ((n / (N + 1)) as f32 + (n % (N + 1)) as f32 / N as f32);
            mids[n / (N + 1)] + vec2(a.cos(), a.sin()) * round
        })
        .collect();
    let whole = [r.shrink2(vec2(round, 0.0)), r.shrink2(vec2(0.0, round))];
    let mut out = egui::Mesh::default();
    for t in m.indices.chunks_exact(3) {
        let mut shape: Vec<(egui::Pos2, [f32; 4])> = t.iter().map(|i| &m.vertices[*i as usize]).map(|v| (v.pos, v.color.to_array().map(f32::from))).collect();
        if !whole.iter().any(|w| shape.iter().all(|v| w.contains(v.0))) {
            // Cut along each side of the plate.
            for (n, a) in edge.iter().enumerate() {
                let b = edge[(n + 1) % edge.len()];
                let side = |q: egui::Pos2| (b.x - a.x) * (q.y - a.y) - (b.y - a.y) * (q.x - a.x);
                let mut next = Vec::with_capacity(shape.len() + 1);
                for (k, v) in shape.iter().enumerate() {
                    let w = &shape[(k + 1) % shape.len()];
                    let (s, e) = (side(v.0), side(w.0));
                    if s >= 0.0 {
                        next.push(*v);
                    }
                    if (s >= 0.0) != (e >= 0.0) {
                        let k = s / (s - e);
                        next.push((v.0.lerp(w.0, k), std::array::from_fn(|n| v.1[n] + (w.1[n] - v.1[n]) * k)));
                    }
                }
                shape = next;
            }
        }
        let first = out.vertices.len() as u32;
        for (at, [r, g, b, a]) in &shape {
            out.colored_vertex(*at, Color32::from_rgba_premultiplied(*r as u8, *g as u8, *b as u8, *a as u8));
        }
        for n in 2..shape.len() as u32 {
            out.add_triangle(first, first + n - 1, first + n);
        }
    }
    out
}

/// A colour as light, `k` of it: added to what is under it.
fn lit(ink: Color32, k: f32) -> Color32 {
    let k = k.clamp(0.0, 1.0);
    let [r, g, b, _] = ink.to_array().map(|v| (f32::from(v) * k) as u8);
    Color32::from_rgba_premultiplied(r, g, b, 0)
}

fn white_light(k: f32) -> Color32 {
    lit(c::WHITE, k)
}

/// A plate with round corners, from one colour to another: across it, or (`down`) from its top.
fn plate(p: &egui::Painter, r: Rect, round: f32, inks: Tones, down: bool) {
    const N: u32 = 8;
    let round = round.min(r.width() / 2.0).min(r.height() / 2.0).max(0.6);
    let mut m = egui::Mesh::default();
    let ink = |at: egui::Pos2| mix(inks[0], inks[1], if down { (at.y - r.top()) / r.height().max(1.0) } else { (at.x - r.left()) / r.width().max(1.0) }.clamp(0.0, 1.0));
    m.colored_vertex(r.center(), ink(r.center()));
    let corners = [(r.right_bottom(), vec2(-1.0, -1.0)), (r.left_bottom(), vec2(1.0, -1.0)), (r.left_top(), vec2(1.0, 1.0)), (r.right_top(), vec2(-1.0, 1.0))];
    for (n, (corner, inward)) in corners.into_iter().enumerate() {
        let mid = corner + inward * round;
        for k in 0..=N {
            let a = std::f32::consts::FRAC_PI_2 * (n as f32 + k as f32 / N as f32);
            let way = vec2(a.cos(), a.sin());
            // Its edge, and half a point past it nothing: smooth.
            let edge = mid + way * (round - 0.5);
            m.colored_vertex(edge, ink(edge));
            m.colored_vertex(mid + way * (round + 0.5), Color32::TRANSPARENT);
        }
    }
    let all = (N + 1) * 4;
    for n in 0..all {
        let (a, b) = (1 + n * 2, 1 + (n + 1) % all * 2);
        m.add_triangle(0, a, b);
        m.add_triangle(a, a + 1, b);
        m.add_triangle(b, a + 1, b + 1);
    }
    p.add(m);
}

/// The light around a plate that is picked.
fn halo(p: &egui::Painter, r: Rect, round: f32, ink: Color32, k: f32) {
    if k > 0.0 {
        p.add(egui::Shadow { offset: [0, 2], blur: 22, spread: 0, color: ink.gamma_multiply(0.55 * k) }.as_shape(r, CornerRadius::same(round as u8)));
    }
}

/// The light on a plate's upper edge: one point tall, gone before its corners.
fn lip(p: &egui::Painter, r: Rect, round: f32, k: f32) {
    let (a, b, y) = (r.left() + round * 0.7, r.right() - round * 0.7, r.top() + 1.0);
    let mut m = egui::Mesh::default();
    for (x, ink) in [(a, Color32::TRANSPARENT), (a + (b - a) * 0.25, white_light(k)), (b - (b - a) * 0.25, white_light(k)), (b, Color32::TRANSPARENT)] {
        m.colored_vertex(pos2(x, y), ink);
        m.colored_vertex(pos2(x, y + 1.0), ink);
    }
    for n in 0..3 {
        m.add_triangle(n * 2, n * 2 + 1, n * 2 + 2);
        m.add_triangle(n * 2 + 2, n * 2 + 1, n * 2 + 3);
    }
    p.add(m);
}

/// A plate's thin edge and the light on it.
fn rim(p: &egui::Painter, r: Rect, round: f32, ink: Color32, k: f32) {
    p.rect_stroke(r, CornerRadius::same(round as u8), Stroke::new(1.0, ink), StrokeKind::Inside);
    lip(p, r, round, k);
}

/// The ring around a button that is picked, a little away from it: the same for all of them.
fn ring_of(p: &egui::Painter, r: Rect, round: f32, k: f32) {
    if k > 0.0 {
        p.rect_stroke(r.expand(3.0), CornerRadius::same(round as u8 + 3), Stroke::new(2.0, c::WHITE.gamma_multiply(k)), StrokeKind::Outside);
    }
}

/// An arc about `mid` from its left over its top, `part` of it in the two colours, `thick` wide.
fn arc(p: &egui::Painter, mid: egui::Pos2, radius: f32, thick: f32, part: f32, inks: Tones) {
    let piece = |from: f32, to: f32, inks: Tones| {
        let n = ((to - from) * 48.0).ceil().max(1.0) as u32;
        let mut m = egui::Mesh::default();
        for i in 0..=n {
            let t = from + (to - from) * i as f32 / n as f32;
            let a = std::f32::consts::PI * (1.0 + t);
            let ink = mix(inks[0], inks[1], t);
            for (off, ink) in [(-thick / 2.0 - 0.6, Color32::TRANSPARENT), (-thick / 2.0 + 0.4, ink), (thick / 2.0 - 0.4, ink), (thick / 2.0 + 0.6, Color32::TRANSPARENT)] {
                m.colored_vertex(mid + vec2(a.cos(), a.sin()) * (radius + off), ink);
            }
            if i > 0 {
                for k in 0..3 {
                    let (a, b) = ((i - 1) * 4 + k, i * 4 + k);
                    m.add_triangle(a, a + 1, b);
                    m.add_triangle(b, a + 1, b + 1);
                }
            }
        }
        p.add(m);
    };
    piece(0.0, 1.0, [Color32::from_white_alpha(20); 2]);
    if part > 0.0 {
        piece(0.0, part.min(1.0), inks);
        for (t, ink) in [(0.0, inks[0]), (part.min(1.0), mix(inks[0], inks[1], part.min(1.0)))] {
            let a = std::f32::consts::PI * (1.0 + t);
            p.circle_filled(mid + vec2(a.cos(), a.sin()) * radius, thick / 2.0, ink);
        }
    }
}

/// The letters of this version's titles and values: Segoe UI Semibold, as in F9 and F10.
fn firm(px: f32) -> FontId {
    font(px, "semibold")
}

/// `text` on at most `rows` lines of `room`.
pub(super) fn lines_of(ui: &egui::Ui, text: &str, f: FontId, ink: Color32, room: f32, rows: usize) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple(text.to_owned(), f, ink, room.max(40.0));
    job.wrap.max_rows = rows;
    ui.painter().layout_job(job)
}

impl App {
    /// The version for a pad is what is drawn, or about to be.
    pub(super) fn pad_version(&self) -> bool {
        self.mode.stage != Stage::Away
    }

    /// It takes the whole screen or leaves it, right now.
    pub(super) fn mode_turning(&self) -> bool {
        self.mode.turning.is_some()
    }

    /// It has the whole screen, without the window's own buttons.
    pub(super) fn mode_full(&self) -> bool {
        self.mode.full
    }

    /// The opening card is there, or was a moment ago.
    pub(super) fn pad_early(&self, ctx: &egui::Context) -> bool {
        let now = ctx.input(|i| i.time);
        !self.splash_done || self.opened_at.is_some_and(|t| now < t + f64::from(SPLASH_SECS) + 0.5)
    }

    /// The pad's middle button, twice: from one version to the other.
    pub(super) fn pad_switch(&mut self, ctx: &egui::Context) {
        if self.pad_version() {
            if !egui::Popup::is_any_open(ctx) && self.dialogs.is_empty() && !self.upd_open {
                self.mode_press(Key::Home);
            }
            return;
        }
        // (Not over a question, nor before the window has its size after the opening card.)
        if !self.pad_early(ctx) && self.dialogs.is_empty() && !self.upd_open && self.folder_rx.is_none() && self.share_rx.is_none() {
            egui::Popup::close_all(ctx);
            self.open_pad_version(ctx, false);
        }
    }

    /// Opens it: `asked` by its button in the usual version, with the whole presentation.
    pub(super) fn open_pad_version(&mut self, ctx: &egui::Context, asked: bool) {
        // (The game's program is asked for the card's name as the launcher opens, which is no game that runs.)
        self.mode.quiet = self.game_was_running || crate::pad::is_over_the_game() || (self.hw_rx.is_none() && !cfg!(test) && paths::game_running());
        self.mode.stage = if self.mode.quiet { Stage::Here } else { Stage::Coming { since: f64::INFINITY, whole: asked || !self.mode.seen } };
        self.mode.zoom = Some(ctx.zoom_factor());
        (self.mode.tab_at, self.mode.used_at) = (f64::INFINITY, f64::INFINITY);
        (self.mode.list, self.mode.show) = (None, true);
        // (The way in is known, then.)
        self.pad.hint = None;
        if let Some(id) = ctx.memory(|m| m.focused()) {
            ctx.memory_mut(|m| m.surrender_focus(id));
        }
    }

    pub(super) fn close_pad_version(&mut self) {
        if !self.pad_version() {
            return;
        }
        if matches!(self.mode.stage, Stage::Coming { .. }) {
            sound::stop();
        }
        self.cue(Cue::Leave);
        (self.mode.stage, self.mode.act, self.mode.list) = (Stage::Away, None, None);
        // The usual page comes in as it does.
        self.page_at = f64::INFINITY;
    }

    /// The window's size for the version there is: the whole screen for a pad's, and everything as large as the room there
    /// allows. True while it changes, only the dark drawn.
    pub(super) fn mode_screen(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) -> bool {
        let here = self.pad_version();
        let room = ctx.content_rect().size() * ctx.zoom_factor();
        let now = ctx.input(|i| i.time);
        // (Never over the game: two windows as large as the screen, one see-through, and Windows stopped drawing this one.)
        let full = here && !self.mode.quiet && !self.mode_with_game() && self.s.on("pad_full");
        if full != self.mode.full {
            self.mode.full = full;
            self.mode.turning = Some((room, now));
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(full));
        }
        let zoom = if here {
            // In steps of a twentieth: a window being drawn larger does not make new letters for each of its sizes.
            Some(((room.x / 1080.0).min(room.y / 740.0).clamp(1.0, 3.5) * 20.0).floor() / 20.0)
        } else {
            self.mode.zoom.take()
        };
        if let Some(zoom) = zoom.filter(|z| (z - ctx.zoom_factor()).abs() > 0.001) {
            ctx.set_zoom_factor(zoom);
        }
        let Some((was, since)) = self.mode.turning else { return false };
        // It has it as its size is another one; the letters' new size is there a frame later.
        if (room - was).length() > 2.0 && self.mode.turning.is_some() && now - since < 0.35 {
            self.mode.turning = Some((was, since.min(now - 0.33)));
        }
        if now - since >= 0.36 {
            self.mode.turning = None;
            return false;
        }
        ui.painter().rect_filled(ui.max_rect(), CornerRadius::ZERO, if self.glass { self.glass_fill().1 } else { c::FRAME });
        true
    }

    #[cfg(test)]
    pub(super) fn mode_place(&self) -> (usize, usize) {
        (self.mode.tab, self.mode.at[self.mode.tab])
    }

    #[cfg(test)]
    pub(super) fn mode_rows_count(&self) -> usize {
        self.mode_lines(self.mode.tab).len()
    }

    #[cfg(test)]
    pub(super) fn mode_words(&self, tab: usize) -> Vec<String> {
        self.mode_lines(tab).into_iter().map(|l| l.title).collect()
    }

    /// How many choices the picked row has.
    #[cfg(test)]
    pub(super) fn mode_choices(&self) -> Option<usize> {
        let (tab, at) = self.mode_place();
        if let What::Pick { values, .. } = &self.mode_lines(tab)[at].what { Some(values.len()) } else { None }
    }

    /// A press while the version for a pad is there.
    pub(super) fn mode_press(&mut self, key: Key) {
        if let Stage::Coming { since, whole } = self.mode.stage {
            // Any of them ends the presentation.
            if since.is_finite() {
                self.mode.stage = Stage::Coming { since: f64::NEG_INFINITY, whole };
                sound::stop();
            }
            return;
        }
        self.mode.used_at = f64::INFINITY;
        if let Some(cue) = self.mode_does(key) {
            self.cue(cue);
        }
    }

    /// Does it; its sound.
    fn mode_does(&mut self, key: Key) -> Option<Cue> {
        let tab = self.mode.tab;
        let lines = self.mode_lines(tab);
        let at = self.mode.at[tab].min(lines.len() - 1);
        let line = &lines[at];
        if let (Some(n), What::Pick { values, .. }) = (self.mode.list, &line.what) {
            return match key {
                Key::Up | Key::Down => {
                    let to = if key == Key::Up { n.saturating_sub(1) } else { (n + 1).min(values.len() - 1) };
                    self.mode.list = Some(to);
                    Some(if to == n { Cue::Edge } else { Cue::Move(key == Key::Down) })
                }
                Key::Accept => {
                    self.mode_set(line, n);
                    self.mode.list = None;
                    Some(Cue::Accept)
                }
                Key::Back | Key::Left => {
                    self.mode.list = None;
                    Some(Cue::Back)
                }
                _ => None,
            };
        }
        match key {
            Key::Prev | Key::Next => {
                self.mode_tab((tab + if key == Key::Next { 1 } else { TABS.len() - 1 }) % TABS.len());
                Some(Cue::Tab(key == Key::Next))
            }
            // The first tab: PLAY, and the tiles side by side under it.
            Key::Up | Key::Down | Key::Left | Key::Right if tab == 0 => {
                let to = match (key, at) {
                    (Key::Up, TILES..) => 0,
                    (Key::Down, 0..TILES) => self.mode.tile.clamp(TILES, lines.len() - 1),
                    (Key::Left, 1) => 0,
                    (Key::Right, 0) => 1,
                    (Key::Left, n) if n > TILES => n - 1,
                    (Key::Right, TILES..) => (at + 1).min(lines.len() - 1),
                    _ => at,
                };
                self.mode_pick(to);
                Some(if to == at { Cue::Edge } else { Cue::Move(matches!(key, Key::Down | Key::Right)) })
            }
            Key::Up | Key::Down => {
                let to = if key == Key::Up { at.saturating_sub(1) } else { (at + 1).min(lines.len() - 1) };
                self.mode_pick(to);
                Some(if to == at { Cue::Edge } else { Cue::Move(key == Key::Down) })
            }
            Key::Left | Key::Right => Some(self.mode_step(line, key == Key::Right)),
            Key::Accept => {
                match &line.what {
                    What::Do(act) => self.mode.act = Some(*act),
                    // Two of them: the other one. More: their list.
                    What::Pick { values, at, .. } if values.len() == 2 => {
                        let to = usize::from(*at == Some(0));
                        self.mode_set(line, to);
                        return Some(Cue::Change(to == 1));
                    }
                    What::Pick { at, .. } => self.mode.list = Some(at.unwrap_or(0)),
                }
                // (The way out has a sound of its own.)
                (self.mode.act != Some(Act::Out)).then_some(Cue::Accept)
            }
            Key::Back => {
                let first = tab == 0 && at == 0;
                // AURIX 0.4.34: over the game, back at the very start, it goes back to the game as the middle button twice
                // does (and as the F10 menu's own back does). Not elsewhere: there it changes nothing, as before.
                if first && crate::pad::is_over_the_game() {
                    return self.mode_does(Key::Home);
                }
                self.mode_tab(0);
                if tab == 0 {
                    self.mode_pick(0);
                }
                Some(if first { Cue::Edge } else { Cue::Back })
            }
            Key::Start => {
                self.mode.act = Some(Act::Play);
                Some(if self.mode_can_play() { Cue::Accept } else { Cue::Edge })
            }
            Key::Full if self.mode_with_game() => Some(Cue::Edge),
            Key::Full => {
                let on = !self.mode.full;
                self.mode_whole(on);
                Some(Cue::Change(on))
            }
            Key::Home => {
                // Opened over the game: back to it, as the menu closes there.
                crate::pad::leave_the_game(true);
                self.mode.act = Some(Act::Out);
                None
            }
        }
    }

    fn mode_can_play(&self) -> bool {
        self.root.layer.is_some() && self.task.is_none() && self.folder_rx.is_none() && self.prep.is_none() && !self.game_was_running
    }

    /// The game is open: this panel stays in its window, over it or beside it.
    fn mode_with_game(&self) -> bool {
        self.game_was_running || crate::pad::is_over_the_game()
    }

    fn mode_whole(&mut self, on: bool) {
        self.mode.quiet = false;
        self.s.set("pad_full", if on { "on" } else { "off" });
    }

    fn mode_pick(&mut self, n: usize) {
        (self.mode.at[self.mode.tab], self.mode.show) = (n, true);
        if self.mode.tab == 0 && n >= TILES {
            self.mode.tile = n;
        }
    }

    fn mode_tab(&mut self, n: usize) {
        if n != self.mode.tab {
            (self.mode.tab, self.mode.tab_at, self.mode.list, self.mode.show) = (n, f64::INFINITY, None, true);
        }
    }

    /// The choice before or after the one there is.
    fn mode_step(&mut self, line: &Line, on: bool) -> Cue {
        let What::Pick { key, values, at, .. } = &line.what else { return Cue::Edge };
        // One of these changes many settings: picked from its list, never in passing.
        if *key == "presets" {
            self.mode.list = Some(at.unwrap_or(0));
            return Cue::Accept;
        }
        let to = match at {
            Some(n) if on => (n + 1).min(values.len() - 1),
            Some(n) => n.saturating_sub(1),
            None => 0,
        };
        if Some(to) == *at {
            return Cue::Edge;
        }
        self.mode_set(line, to);
        Cue::Change(on)
    }

    fn mode_set(&mut self, line: &Line, n: usize) {
        let What::Pick { key, values, .. } = &line.what else { return };
        match *key {
            "presets" => self.take_preset(values[n].parse().unwrap_or(usize::MAX)),
            "pad_full" => self.mode_whole(n == 1),
            "start_as" => self.mode.act = [Act::Prepare(true), Act::Prepare(false), Act::Now].get(n).copied(),
            _ => drop(self.s.set(key, values[n].clone())),
        }
    }

    // ---- what each tab has ----

    fn mode_lines(&self, tab: usize) -> Vec<Line> {
        let pick = |key: &'static str, title: &str, note: &str, values: Vec<String>, labels: Vec<String>, at: Option<usize>| Line {
            title: self.t(title).to_owned(),
            glyph: sign_of(key),
            tones: TONES[tab],
            note: if note.is_empty() { String::new() } else { self.t(note).to_owned() },
            what: What::Pick { key, now: at.map_or_else(|| "—".to_owned(), |n| labels[n].clone()), values, labels, at, tips: Vec::new() },
        };
        let choice = |key: &'static str, title: &str, note: &str| {
            let (values, labels) = self.choices(key);
            let at = values.iter().position(|v| v == self.s.get(key));
            pick(key, title, note, values, labels, at)
        };
        let switch = |key: &'static str, title: &str, note: &str| {
            pick(key, title, note, vec!["off".into(), "on".into()], vec![self.t("v_off").into(), self.t("v_on").into()], Some(usize::from(self.s.on(key))))
        };
        // The same setting by its maker (the whole value each stands for, and its name).
        let maker = |key: &'static str, title: &str, note: &str, all: Vec<(String, &str)>, now: &str| {
            let first = |v: &str| v.split(' ').next().unwrap_or_default().to_owned();
            let at = all.iter().position(|(v, _)| first(v) == now);
            let (values, labels) = all.into_iter().map(|(v, l)| (v, l.to_owned())).unzip();
            pick(key, title, note, values, labels, at)
        };
        let l = self.root.layer.as_ref();
        match tab {
            0 => {
                let mut all = Vec::new();
                let act = |title: &str, note: String, act: Act| Line { title: self.t(title).to_owned(), glyph: act.sign(), tones: act.tones(), note, what: What::Do(act) };
                if self.stopping.is_some() || self.game_was_running {
                    all.push(act(if self.stopping.is_some() { "stopping" } else { "stop" }, self.t("stop_tip").to_owned(), Act::Stop));
                    all.push(act("restart", self.t("restart_tip").to_owned(), Act::Restart));
                } else if let Some(run) = &self.prep {
                    // (How far it is: the bar under them, [`Self::mode_prep`].)
                    all.push(act("play", self.t(if run.then_play { "prep_title_play" } else { "prep_title" }).to_owned(), Act::Play));
                    all.push(act("prep_cancel", String::new(), Act::Cancel));
                } else {
                    let note = self.hw.as_ref().map_or_else(String::new, |h| gpu_short(&h.gpu));
                    all.push(act("play", if self.ok() { note } else { self.t("missing").to_owned() }, Act::Play));
                    let ways = ["pm_prepared", "pm_only", "pm_now"];
                    let mut line = pick("start_as", "shaders_load", "", ways.iter().map(|w| (*w).to_owned()).collect(), ways.iter().map(|w| self.t(w).to_owned()).collect(), None);
                    (line.glyph, line.tones) = (Act::Prepare(true).sign(), RED);
                    if let What::Pick { tips, .. } = &mut line.what {
                        *tips = ["pm_prepared_note", "pm_only_note", "pm_now_note"].iter().map(|w| self.t(w).to_owned()).collect();
                    }
                    all.push(line);
                }
                let (segs, _): (Vec<_>, Vec<_>) = self.preset_list().into_iter().unzip();
                let at = segs.iter().position(|s| s.picked);
                let open: Vec<usize> = (0..segs.len()).filter(|&n| segs[n].enabled).collect();
                let mut line = pick(
                    "presets",
                    "presets_row",
                    "pre_custom_tip",
                    open.iter().map(ToString::to_string).collect(),
                    open.iter().map(|&n| segs[n].label.clone()).collect(),
                    at.and_then(|at| open.iter().position(|&n| n == at)),
                );
                line.tones = VIOLET;
                if let What::Pick { now, tips, .. } = &mut line.what {
                    *tips = open.iter().map(|&n| segs[n].tip.clone()).collect();
                    match at {
                        Some(n) => line.note.clone_from(&segs[n].tip),
                        None => self.t("pre_custom").clone_into(now),
                    }
                }
                all.push(line);
                if let Some(h) = &self.hw {
                    let note = fmt(self.t("reco_note"), &[&gpu_short(&h.gpu), &format!("{:.0}", h.vram_gb), &h.screen_w.to_string(), &h.screen_h.to_string(), &h.hz.to_string(), &format!("{:.0}", h.ram_gb)]);
                    all.push(act("reco", note, Act::Reco));
                }
                // With the game open it is the game's window that this changes, not this panel's.
                let whole = if self.game_was_running {
                    let (values, labels) = self.choices("window_mode");
                    let now = self.s.get("window_mode");
                    let of = |v: &str| labels[values.iter().position(|x| x == v).unwrap_or(0)].clone();
                    let over = if now == "windowed" { "fullscreen" } else { now };
                    pick("window_mode", "pad_full", "window_note", vec!["windowed".into(), over.into()], vec![of("windowed"), of(over)], Some(usize::from(now != "windowed")))
                } else {
                    switch("pad_full", "pad_full", "pad_full_note")
                };
                all.push(Line { tones: BLUE, ..whole });
                all.push(act("pad_normal", self.t("pad_normal_note").to_owned(), Act::Out));
                all
            }
            1 => {
                let comma = self.lang.marks().1.to_string();
                let (values, labels) = (-20..=20)
                    .map(|n| {
                        let ev = f64::from(n) / 10.0;
                        if n == 0 { ("0".to_owned(), "0".to_owned()) } else { (format!("{ev:.1}"), format!("{ev:+.1}").replace('.', &comma)) }
                    })
                    .unzip();
                let ev = (self.s.get("exposure").parse::<f64>().unwrap_or(0.0) * 10.0).round() as i32;
                let mut exposure = pick("exposure", "exposure", "", values, labels, Some((ev.clamp(-20, 20) + 20) as usize));
                // (Its note's second half is the mouse's.)
                self.t("exposure_note").split([';', '；']).next().unwrap_or_default().clone_into(&mut exposure.note);
                vec![
                    choice("window_mode", "window", "window_note"),
                    choice("resolution", "resolution", "resolution_note"),
                    choice("frame_rate", "rate", "rate_note"),
                    choice("smooth", "smooth", "smooth_note"),
                    exposure,
                    choice("lens_flares", "lens_flares", "lens_flares_note"),
                    choice("interior_light", "interior", "interior_note"),
                ]
            }
            2 => {
                let mut all = Vec::new();
                let now = self.s.get("upscaler");
                let (by, mode) = now.split_once(' ').unwrap_or(("fsr", "native"));
                // From the game's own to a maker's: Quality.
                let mode = if by == "game" { "quality" } else { mode };
                let helixsr = !self.has_nvidia && play::helixsr_dll(l).is_some();
                let mut makers = vec![(format!("fsr {mode}"), "AMD FSR")];
                // (What is not downloaded yet is the usual version's to get.)
                if by == "xess" || play::has_xess_sr(l) {
                    makers.push((format!("xess {mode}"), "Intel XeSS"));
                }
                if self.has_nvidia || helixsr {
                    makers.push((format!("dlss {mode}"), if helixsr { "DLSS (HelixSR)" } else { "NVIDIA DLSS" }));
                }
                makers.push((play::GAME_NATIVE.to_owned(), self.t("up_game")));
                all.push(maker("upscaler", "upscaler", upscaler_note(by, play::has_fsr(l)), makers, by));
                let (values, labels): (Vec<String>, Vec<String>) = if by == "game" {
                    [(play::GAME_NATIVE, "m_game_full"), ("game taa", "m_game_own")].iter().map(|(v, k)| ((*v).to_owned(), self.t(k).to_owned())).unzip()
                } else {
                    MODES.iter().map(|(v, k)| (format!("{by} {v}"), self.t(k).to_owned())).unzip()
                };
                let at = values.iter().position(|v| v == now);
                let mut line = Line { glyph: "\u{E9A6}", ..pick("upscaler", "up_mode", "", values, labels, at) };
                let (out, scale) = (perf::output_size(&self.s, self.screen()), perf::render_scale(now));
                let size = |n: u32| format!("{:.0}", f64::from(n) * scale);
                line.note = fmt(self.t("up_mode_note"), &[&size(out.0), &size(out.1), &out.0.to_string(), &out.1.to_string()]);
                all.push(line);
                if !self.has_nvidia && play::helixsr_k_dll(l).is_some() {
                    all.push(choice("dlss_model", "dlss_model", "dlss_model_note"));
                }
                all.push(choice("fsr_version", "fsr_version", "fsr_version_note"));
                all.push(choice("sharpening", "sharpening", "sharpening_note"));
                let now = self.s.get("frame_generation");
                let (by, times) = now.split_once(' ').unwrap_or(("off", "2x"));
                let mut makers = vec![("off".to_owned(), self.t("fg_off")), (format!("fsr {times}"), "AMD FSR"), (format!("mvfg {times}"), "MVFG")];
                if by == "xess" || play::has_xess(l) {
                    makers.push((format!("xess {times}"), "Intel XeSS"));
                }
                if self.has_nvidia {
                    makers.push(("dlss 2x".to_owned(), "DLSS"));
                }
                all.push(maker("frame_generation", "framegen", framegen_note(by, times), makers, by));
                if matches!(by, "fsr" | "mvfg" | "xess") {
                    let (values, labels): (Vec<_>, Vec<_>) = ["2", "3", "4"].iter().map(|n| (format!("{by} {n}x"), format!("{n}×"))).unzip();
                    let at = values.iter().position(|v| v == now);
                    all.push(Line { glyph: "\u{E8EE}", ..pick("frame_generation", "fg_times", "fg_times_note", values, labels, at) });
                }
                all
            }
            3 => {
                let mut all = vec![
                    choice("texture_detail", "texture", "texture_note"),
                    choice("anisotropy", "aniso", "aniso_note"),
                    choice("stream_budget", "budget", "budget_note"),
                ];
                // AURIX 0.4.34: as on the Quality page, only on a card with ray tracing.
                if self.has_ray_tracing() {
                    all.push(choice("ray_tracing", "ray_tracing", "ray_tracing_note"));
                }
                all.extend([
                    choice("draw_scale", "draw_scale", "draw_scale_note"),
                    choice("crowd_density", "crowd", "crowd_note"),
                    choice("traffic_density", "traffic", "traffic_note"),
                ]);
                all
            }
            _ => [
                choice("input", "input", "input_note"),
                choice("prompts", "prompts", "prompts_note"),
                choice("skip_intro", "skip_intro", "skip_intro_note"),
                switch("first_person", "first_person", "first_person_note"),
                switch("anti_lag", "antilag", "antilag_note"),
                switch("ds_triggers", "triggers", "triggers_note"),
                switch("pad_full", "pad_full", "pad_full_note"),
                switch("glass", "glass", "glass_note"),
                choice("glass_see", "glass_see", "glass_see_note"),
                switch("pad_sound", "pad_sound", "pad_sound_note"),
                choice("pad_volume", "pad_volume", "pad_volume_note"),
            ]
            .into_iter()
            .filter(|l| !self.mode_with_game() || !matches!(l.what, What::Pick { key: "pad_full", .. }))
            .collect(),
        }
    }

    // ---- drawing ----

    /// The version for a pad drawn, if it is what is shown: true then, and the usual pages are not. While the pad's card
    /// comes in the window, both: the usual page is still under it.
    pub(super) fn draw_pad_version(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) -> bool {
        let now = ui.input(|i| i.time);
        match self.mode.stage {
            Stage::Away => return false,
            Stage::Coming { since, whole } => {
                if since == f64::INFINITY {
                    self.mode.stage = Stage::Coming { since: now, whole };
                    self.cue(if whole { Cue::Whole } else { Cue::Found });
                } else if now - since >= f64::from(REVEAL[usize::from(whole)] + REVEAL_LONG) {
                    self.mode.seen |= whole;
                    self.mode.stage = Stage::Here;
                }
                ctx.request_repaint();
                // Until the dark is whole.
                if !self.mode.full && ctx.zoom_factor() == self.mode.zoom.unwrap_or(1.0) && (since == f64::INFINITY || now - since < 0.35) {
                    return false;
                }
            }
            Stage::Here => {}
        }
        self.mode_keys(ctx);
        for at in [&mut self.mode.tab_at, &mut self.mode.used_at] {
            if *at == f64::INFINITY {
                *at = now;
            }
        }
        self.no_dlss();
        let fill = if self.glass { self.glass_fill().1 } else { c::FRAME };
        egui::CentralPanel::default().frame(egui::Frame::new().fill(fill)).show(ui, |ui| self.mode_page(ui));
        if self.pad.on {
            ctx.set_cursor_icon(egui::CursorIcon::None);
        }
        match self.mode.act.take() {
            Some(Act::Play) if self.mode_can_play() => self.play_as(ctx, play::Mode::Usual),
            Some(Act::Now) if self.mode_can_play() => self.play_as(ctx, play::Mode::Now),
            Some(Act::Prepare(then_play)) if self.mode_can_play() => self.prepare(ctx, then_play),
            Some(Act::Cancel) => {
                if let Some(run) = &mut self.prep {
                    run.stop();
                }
            }
            Some(Act::Restart) if self.stopping.is_none() => self.restart_game(),
            Some(Act::Stop) if self.stopping.is_none() => self.stop_game(),
            Some(Act::Reco) => self.recommend(false),
            Some(Act::Out) => {
                crate::pad::leave_the_game(false);
                self.close_pad_version();
                ctx.request_repaint();
            }
            _ => {}
        }
        true
    }

    /// The keyboard's keys do the same here.
    fn mode_keys(&mut self, ctx: &egui::Context) {
        if self.mode.stage != Stage::Here || !self.dialogs.is_empty() || self.upd_open {
            return;
        }
        const KEYS: [(egui::Key, Key); 9] = [
            (egui::Key::ArrowUp, Key::Up),
            (egui::Key::ArrowDown, Key::Down),
            (egui::Key::ArrowLeft, Key::Left),
            (egui::Key::ArrowRight, Key::Right),
            (egui::Key::Enter, Key::Accept),
            (egui::Key::Escape, Key::Back),
            (egui::Key::PageUp, Key::Prev),
            (egui::Key::PageDown, Key::Next),
            (egui::Key::F11, Key::Full),
        ];
        let pressed: Vec<Key> = ctx.input(|i| KEYS.iter().filter(|(k, _)| i.key_pressed(*k)).map(|(_, k)| *k).collect());
        for key in pressed {
            self.mode_press(key);
        }
    }

    /// The breath of what is picked, from 0 to 1: for a while after each press, and never beside the game.
    fn mode_breath(&self, ui: &egui::Ui) -> f32 {
        let now = ui.input(|i| i.time);
        let left = (24.0 - (now - self.mode.used_at)) as f32;
        if left <= 0.0 || self.game_was_running || !ui.input(|i| i.focused) {
            return 1.0;
        }
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
        1.0 - (0.5 - 0.5 * ((now - self.mode.used_at) as f32 * 3.0).cos()) * (left / 2.0).min(1.0)
    }

    fn mode_page(&mut self, ui: &mut egui::Ui) {
        let s = ui.max_rect();
        let coming = matches!(self.mode.stage, Stage::Coming { .. });
        let whole = matches!(self.mode.stage, Stage::Coming { whole: true, .. });
        let now = ui.input(|i| i.time);
        let want = TONES[self.mode.tab];
        let id = egui::Id::unique("mode_tone");
        // The colours go from one tab's to the next's.
        let eased = |k: usize| {
            let [r, g, b, _] = want[k].to_array();
            let of = |n: usize, v: u8| ease(ui, id.with((k, n)), f32::from(v), 0.35).round() as u8;
            Color32::from_rgb(of(0, r), of(1, g), of(2, b))
        };
        let tones = [eased(0), eased(1)];
        self.mode_back(ui, s, tones);
        let side = if s.width() < 960.0 { 28.0 } else { 44.0 };
        let mark = self.mode_top(ui, s, side, tones, whole);
        let make = self.pad.make();
        self.mode_tabs(ui, Rect::from_min_max(pos2(s.left() + side, s.top() + 90.0), pos2(s.right() - side, s.top() + 132.0)), make, tones);

        let hints = Rect::from_min_max(pos2(s.left(), s.bottom() - HINTS_H), s.max);
        let room = Rect::from_min_max(pos2(s.left() + side, s.top() + 150.0), pos2(s.right() - side, hints.top() - 14.0));
        // The tab comes in from a little below.
        let t = 1.0 - (1.0 - ((now - self.mode.tab_at) / 0.24).clamp(0.0, 1.0) as f32).powi(3);
        if t < 1.0 {
            ui.ctx().request_repaint();
        }
        let lines = self.mode_lines(self.mode.tab);
        let at = self.mode.at[self.mode.tab].min(lines.len() - 1);
        self.mode.at[self.mode.tab] = at;
        let breath = self.mode_breath(ui);
        ui.scope_builder(egui::UiBuilder::new().max_rect(room.translate(vec2(0.0, 14.0 * (1.0 - t)))), |ui| {
            ui.set_opacity(t);
            let room = ui.max_rect();
            if self.mode.tab == 0 {
                self.mode_home(ui, room, &lines, at, breath);
                return;
            }
            let left = Rect::from_min_max(room.min, pos2(room.left() + (room.width() - 20.0) * 0.575, room.bottom()));
            let right = Rect::from_min_max(pos2(left.right() + 20.0, room.top()), room.max);
            self.mode_rows(ui, left, &lines, at, breath);
            self.mode_side(ui, right, &lines[at], tones);
        });
        self.mode_hints(ui, hints, side, make, &lines[at]);
        if self.mode.tab == 0 && self.mode.list.is_some() {
            self.mode_sheet(ui, s, &lines[at], breath);
        }
        if coming {
            self.presentation(ui, s, mark, now);
        }
    }

    /// Behind everything: the dark, the tab's colours as light, and AURIX's slants.
    fn mode_back(&self, ui: &egui::Ui, s: Rect, tones: Tones) {
        let p = ui.painter();
        let k = if self.glass { 0.75 } else { 1.0 };
        glow(p, pos2(s.right() - s.width() * 0.10, s.top() - s.height() * 0.10), s.height() * 1.15, lit(tones[0], 0.34 * k));
        glow(p, pos2(s.left() + s.width() * 0.04, s.bottom() + s.height() * 0.12), s.height() * 0.95, lit(tones[1], 0.20 * k));
        glow(p, pos2(s.center().x, s.bottom() + s.height() * 0.45), s.width() * 0.62, lit(tones[0], 0.16 * k));
        for (n, (wide, k)) in [(80.0f32, 0.13f32), (30.0, 0.10), (120.0, 0.055), (26.0, 0.05), (60.0, 0.03)].iter().enumerate() {
            slant(p, s.right() - 30.0 - n as f32 * 118.0, *wide, s.top(), s.bottom(), lit(tones[n % 2], *k), lit(tones[0], 0.0));
        }
    }

    /// The top: the logo and this version's name; the time, the pad and its battery. Where the symbol's middle is.
    fn mode_top(&mut self, ui: &mut egui::Ui, s: Rect, side: f32, tones: Tones, coming: bool) -> egui::Pos2 {
        let (left, y) = (s.left() + side - 4.0, s.top() + MARK.y);
        // (The symbol of the presentation comes to its place.)
        let (_, logo) = self.logo(ui, left, y, 28.0, coming);
        let word = self.t("pad_mode");
        let w = text_w(ui, word, strong());
        let tag = Rect::from_min_size(pos2(logo.right() + 18.0, y - 18.0), vec2(w + 26.0, 27.0));
        if tag.right() < s.right() - side - 330.0 {
            plate(ui.painter(), tag, 13.5, [tones[0].gamma_multiply(0.24), tones[1].gamma_multiply(0.12)], false);
            ui.painter().rect_stroke(tag, CornerRadius::same(13), Stroke::new(1.0, tones[0].gamma_multiply(0.55)), StrokeKind::Inside);
            paint_text(ui, tag.center(), Align2::CENTER_CENTER, word, strong(), c::WHITE);
        }
        // Under the window's own buttons, where it has them.
        let y = if self.mode.full { y - 5.0 } else { s.top() + 54.0 };
        let [hour, minute, second] = if cfg!(test) { [18, 42, 0] } else { paths::clock() };
        let time = paint_text(ui, pos2(s.right() - side, y), Align2::RIGHT_CENTER, &format!("{hour:02}:{minute:02}"), firm(21.0), c::WHITE);
        ui.ctx().request_repaint_after(std::time::Duration::from_secs(60 - u64::from(second.min(59))));
        let shown = self.pad.shown();
        let name = shown.map_or(self.t("pad_off"), |p| p.model.name());
        let battery = shown.and_then(|p| p.battery).map(|b| (b, battery_w(ui, b, 1.0)));
        let w = 58.0 + text_w(ui, name, strong()) + battery.map_or(0.0, |(_, w)| w + 14.0) + 14.0;
        let chip = Rect::from_min_size(pos2(time.left() - 18.0 - w, y - 17.0), vec2(w, 34.0));
        plate(ui.painter(), chip, 17.0, [Color32::from_white_alpha(20), Color32::from_white_alpha(12)], false);
        ui.painter().rect_stroke(chip, CornerRadius::same(17), Stroke::new(1.0, Color32::from_white_alpha(18)), StrokeKind::Inside);
        let mid = pos2(chip.left() + 31.0, y);
        match shown {
            Some(p) => self.mode.pictures.pad(ui, mid, 38.0, &Shown { held: 0, sticks: [0; 4], ..p }, RED[0]),
            None => drop(paint_text(ui, mid, Align2::CENTER_CENTER, "\u{E7FC}", icon(18.0), c::SUBTLE)),
        }
        let name = paint_text(ui, pos2(chip.left() + 58.0, y), Align2::LEFT_CENTER, name, strong(), if shown.is_some() { c::TEXT } else { c::MUTED });
        if let Some((b, _)) = battery {
            battery_mark(ui, pos2(name.right() + 14.0, y), b, 1.0);
        }
        pos2(left + 23.0, s.top() + MARK.y)
    }

    /// The tabs in one bar as wide as the page, between the shoulders that turn them: the one open on a plate that slides.
    fn mode_tabs(&mut self, ui: &mut egui::Ui, r: Rect, make: Make, tones: Tones) {
        let f = firm(if r.width() < 860.0 { 13.5 } else { 15.5 });
        let y = r.center().y;
        const IN: f32 = 4.0;
        let cap = pad_cap(ui, pos2(r.left(), y), make, Key::Prev, 1.0);
        let bar = Rect::from_min_max(pos2(r.left() + cap + 12.0, r.top()), pos2(r.right() - cap - 12.0, r.bottom()));
        plate(ui.painter(), bar, 14.0, [Color32::from_black_alpha(110), Color32::from_black_alpha(84)], false);
        ui.painter().rect_stroke(bar, CornerRadius::same(14), Stroke::new(1.0, Color32::from_white_alpha(20)), StrokeKind::Inside);
        let mut x = bar.left() + IN;
        let names = TABS.map(|k| self.t(k.0));
        let words: f32 = names.iter().map(|n| text_w(ui, n, f.clone())).sum();
        // Closer together, then without their signs, where the words are long.
        let room = bar.width() - IN * 2.0 - words;
        let signs = room > TABS.len() as f32 * 48.0;
        let sign_w = if signs { 25.0 } else { 0.0 };
        let pad = ((room / TABS.len() as f32 - sign_w) / 2.0).max(4.0);
        let tabs: Vec<Rect> = names
            .iter()
            .map(|name| {
                let tab = Rect::from_min_size(pos2(x, r.top()), vec2(text_w(ui, name, f.clone()) + sign_w + pad * 2.0, r.height()));
                x = tab.right();
                tab
            })
            .collect();
        let id = egui::Id::unique("mode_tab_plate");
        let on = tabs[self.mode.tab];
        let (a, b) = (ease(ui, id.with("a"), on.left(), 0.18), ease(ui, id.with("b"), on.right(), 0.18));
        let under = Rect::from_min_max(pos2(a, r.top() + IN), pos2(b, r.bottom() - IN));
        halo(ui.painter(), under, 11.0, tones[0], 0.6);
        plate(ui.painter(), under, 11.0, tones, false);
        lip(ui.painter(), under, 11.0, 0.34);
        let mut to = None;
        for (n, (name, tab)) in names.iter().zip(&tabs).enumerate() {
            let resp = ui.interact(*tab, egui::Id::unique(("mode_tab", n)), Sense::CLICK);
            let t = fade(ui, resp.id, self.mode.tab == n);
            let h = fade(ui, resp.id.with("over"), resp.hovered());
            let ink = mix(mix(c::MUTED, c::TEXT, h), c::WHITE, t);
            if signs {
                paint_text(ui, pos2(tab.left() + pad + 8.0, y), Align2::CENTER_CENTER, TABS[n].1, icon(15.0), ink);
            }
            paint_text(ui, pos2(tab.left() + pad + sign_w, y), Align2::LEFT_CENTER, name, f.clone(), ink);
            if resp.clicked() {
                to = Some(n);
            }
        }
        pad_cap(ui, pos2(r.right() - cap, y), make, Key::Next, 1.0);
        if let Some(n) = to
            && n != self.mode.tab
            && self.mode.stage == Stage::Here
        {
            self.cue(Cue::Tab(n > self.mode.tab));
            self.mode_tab(n);
        }
    }

    /// The first tab: this PC, the pad and PLAY, and the tiles under them.
    fn mode_home(&mut self, ui: &mut egui::Ui, room: Rect, lines: &[Line], at: usize, breath: f32) {
        let low = room.height() < 400.0;
        let tall = if low { 104.0 } else { (room.height() * 0.32).clamp(150.0, 196.0) };
        let hero = Rect::from_min_max(room.min, pos2(room.right(), room.bottom() - tall - 16.0));
        let mut hit = None;
        // The hero: the slants over a dark red.
        plate(ui.painter(), hero, 22.0, [Color32::from_rgb(70, 14, 26), Color32::from_rgb(26, 14, 22)], true);
        let p = ui.painter();
        p.add(within(&glow_mesh(pos2(hero.right() - hero.width() * 0.2, hero.center().y), hero.width() * 0.42, lit(RED[1], 0.34)), hero, 22.0));
        for (n, (wide, k)) in [(58.0f32, 0.62f32), (24.0, 0.44), (90.0, 0.26), (20.0, 0.2), (46.0, 0.12), (16.0, 0.08)].iter().enumerate() {
            let m = slant_mesh(hero.right() - 40.0 - n as f32 * 84.0, *wide, [hero.top(), hero.bottom()], [lit(RED[n % 2], *k), lit(RED[0], k * 0.10)]);
            p.add(within(&m, hero, 22.0));
        }
        rim(ui.painter(), hero, 22.0, Color32::from_white_alpha(24), 0.16);
        // The pad, at its right.
        let wide = ((hero.height() - if low { 62.0 } else { 92.0 }) * 1.5).min(hero.width() * 0.40);
        let mid = pos2(hero.right() - 40.0 - wide.max(200.0) / 2.0, hero.center().y - if low { 16.0 } else { 20.0 });
        let x = hero.left() + if low { 26.0 } else { 36.0 };
        let words = mid.x - wide.max(200.0) / 2.0 - x - 16.0;
        match self.pad.shown() {
            Some(shown) => {
                glow(ui.painter(), mid, wide * 0.72, lit(c::WHITE, 0.10));
                self.mode.pictures.pad(ui, mid, wide, &shown, RED[0]);
                self.mode_pad_words(ui, pos2(mid.x, hero.bottom() - if low { 24.0 } else { 36.0 }), hero.right() - 14.0, shown);
            }
            None => drop(self.symbol(&ui.painter().clone(), mid, wide * 0.55, 0.30)),
        }
        // Whether all is ready, this PC's card, its memory and its screen.
        let (tone, state) = self.state();
        let y = hero.top() + if low { 24.0 } else { 38.0 };
        status_dot(ui, pos2(x + 5.0, y), tone);
        let word = paint_text(ui, pos2(x + 20.0, y), Align2::LEFT_CENTER, state, strong(), c::TEXT);
        if let Some(fps) = self.live.as_ref().and_then(|m| m.last) {
            paint_text(ui, pos2(word.right() + 14.0, y), Align2::LEFT_CENTER, &format!("{fps:.0} FPS"), strong(), RED[1]);
        }
        let name = self.hw.as_ref().map_or_else(|| "AURIX RX".to_owned(), |h| gpu_short(&h.gpu));
        let mut big = if low { 25.0 } else { 38.0 };
        while big > 18.0 && text_w(ui, &name, firm(big)) > words {
            big -= 1.0;
        }
        paint_cut(ui, pos2(x - 1.0, y + if low { 13.0 } else { 18.0 }), &name, firm(big), c::WHITE, words);
        if let Some(h) = self.hw.as_ref().filter(|_| !low) {
            let mut at = pos2(x, y + 82.0);
            for (word, ink) in [
                (format!("{:.0} GB VRAM", h.vram_gb), RED[1]),
                (format!("{:.0} GB RAM", h.ram_gb), VIOLET[1]),
                (format!("{} × {}", h.screen_w, h.screen_h), BLUE[1]),
                (format!("{} Hz", h.hz), GREEN[1]),
            ] {
                let w = text_w(ui, &word, strong()) + 34.0;
                if at.x + w > x + words {
                    at = pos2(x, at.y + 34.0);
                }
                let tag = Rect::from_min_size(at, vec2(w, 28.0));
                plate(ui.painter(), tag, 9.0, [Color32::from_black_alpha(110), Color32::from_black_alpha(84)], false);
                ui.painter().rect_stroke(tag, CornerRadius::same(9), Stroke::new(1.0, Color32::from_white_alpha(18)), StrokeKind::Inside);
                ui.painter().circle_filled(pos2(tag.left() + 14.0, tag.center().y), 4.0, ink);
                paint_text(ui, pos2(tag.left() + 24.0, tag.center().y), Align2::LEFT_CENTER, &word, strong(), c::TEXT);
                at.x += w + 8.0;
            }
        }
        // PLAY, or Stop, and beside it, as large, the other ways to start, or to start again. While the shaders are made
        // ready both stand a little higher, and the bar is under them.
        let (high, most, gap) = if low { (48.0, 200.0, 14.0) } else { (72.0, 256.0, 16.0) };
        let wide = ((words - gap) / 2.0).min(most);
        let k = ease(ui, egui::Id::unique("mode_prep_at"), if self.prep.is_some() { 1.0 } else { 0.0 }, 0.28);
        let top = hero.bottom() - high - if low { 20.0 + 24.0 * k } else { 34.0 + 30.0 * smooth(k) };
        let faces = self.mode_faces(lines);
        // Both titles in one size.
        let (mut size, least) = if low { (14.5, 11.0) } else { (19.0, 13.0) };
        let space = wide - if low { 60.0 } else { 88.0 };
        while size > least && faces.iter().any(|f| text_w(ui, &f[0], firm(size)) > space) {
            size -= 0.5;
        }
        for (n, face) in faces.iter().enumerate() {
            let r = Rect::from_min_size(pos2(x + (wide + gap) * n as f32, top), vec2(wide, high));
            if self.mode_button(ui, r, n, &lines[n], face, at == n, [size, breath]) {
                hit = Some(n);
            }
        }
        let bar = Rect::from_min_size(pos2(x + 1.0, top + high + if low { 12.0 } else { 17.0 }), vec2(wide * 2.0 + gap - 2.0, if low { 5.0 } else { 8.0 }));
        self.mode_prep(ui, bar, low, k);
        // The tiles.
        let n = lines.len() - TILES;
        let w = (room.width() - 14.0 * (n as f32 - 1.0)) / n as f32;
        // Their titles in one size: the one that leaves the longest of them on its line, where there is one.
        let (mut size, least) = if low { (13.5, 11.0) } else { (16.5, 13.5) };
        while size > least && lines[TILES..].iter().any(|l| text_w(ui, &l.title, firm(size)) > w - 36.0) {
            size -= 0.5;
        }
        for (k, line) in lines.iter().enumerate().skip(TILES) {
            let tile = Rect::from_min_size(pos2(room.left() + (w + 14.0) * (k - TILES) as f32, room.bottom() - tall), vec2(w, tall));
            if self.mode_tile(ui, tile, k, line, at == k, [size, breath]) {
                hit = Some(k);
            }
        }
        if let Some(n) = hit
            && self.mode.stage == Stage::Here
            && self.mode.list.is_none()
        {
            self.mode_pick(n);
            self.mode_press(Key::Accept);
        }
    }

    /// The pad's name and its battery, with the word for how it is, around `mid`, or before `right`.
    fn mode_pad_words(&self, ui: &egui::Ui, mid: egui::Pos2, right: f32, shown: Shown) {
        let mut name = shown.model.name().to_owned();
        if let Some(console) = shown.model.console() {
            name = format!("{name}  ·  {console}");
        }
        let link = shown.cable.map_or("", |cable| if cable { "\u{E88E}" } else { "\u{E702}" });
        let link_w = if link.is_empty() { 0.0 } else { 20.0 };
        let battery = shown.battery.map(|b| (b, battery_w(ui, b, 1.05), self.t(phase_word(b))));
        let w = link_w + text_w(ui, &name, strong()) + battery.map_or(0.0, |(_, w, word)| 16.0 + w + 8.0 + text_w(ui, word, body()));
        let tag = Rect::from_center_size(pos2(mid.x.min(right - w / 2.0 - 15.0), mid.y), vec2(w + 30.0, 32.0));
        plate(ui.painter(), tag, 16.0, [Color32::from_black_alpha(150), Color32::from_black_alpha(110)], false);
        let mut x = tag.left() + 15.0;
        if !link.is_empty() {
            paint_text(ui, pos2(x + 6.0, mid.y), Align2::CENTER_CENTER, link, icon(13.0), BLUE[1]);
            x += link_w;
        }
        x = paint_text(ui, pos2(x, mid.y), Align2::LEFT_CENTER, &name, strong(), c::WHITE).right() + 16.0;
        if let Some((b, w, word)) = battery {
            battery_mark(ui, pos2(x, mid.y), b, 1.05);
            paint_text(ui, pos2(x + w + 8.0, mid.y), Align2::LEFT_CENTER, word, body(), mix(phase_ink(b), c::WHITE, 0.35));
        }
    }

    /// The words of the first tab's two buttons: each one's title and the line under it.
    fn mode_faces(&self, lines: &[Line]) -> [[String; 2]; TILES] {
        std::array::from_fn(|n| {
            let under = match (&lines[n].what, &self.prep) {
                _ if self.stopping.is_some() => "",
                (What::Do(Act::Play), Some(run)) => if run.then_play { "do_soon" } else { "do_wait" },
                (What::Do(Act::Play), None) => "do_play",
                (What::Do(Act::Stop), _) => "do_stop",
                (What::Do(Act::Restart), _) => "do_restart",
                (What::Do(Act::Cancel), _) => "do_cancel",
                _ => "do_shaders",
            };
            [lines[n].title.to_uppercase(), if under.is_empty() { String::new() } else { self.t(under).to_owned() }]
        })
    }

    /// One of the first tab's two buttons, drawn in `r`: its sign on a chip as the tiles have it, its title `size` tall
    /// and what it does under that. The first is the one in AURIX's red; whether it was clicked.
    fn mode_button(&self, ui: &mut egui::Ui, r: Rect, n: usize, line: &Line, [title, under]: &[String; 2], on: bool, [size, breath]: [f32; 2]) -> bool {
        let resp = ui.interact(r, egui::Id::unique(("mode_button", n)), Sense::CLICK);
        let t = fade(ui, resp.id, on);
        let h = fade(ui, resp.id.with("over"), resp.hovered());
        let (first, play) = (n == 0, matches!(line.what, What::Do(Act::Play)));
        let ready = self.stopping.is_none() && self.root.layer.is_some() && !(play && self.prep.is_some());
        let k = if ready { 1.0 } else { 0.0 };
        let r = r.expand(2.0 * t);
        let (p, round) = (ui.painter(), 18.0);
        let dark = Color32::from_rgb(36, 17, 25);
        // PLAY is all of the red, Stop a deep one, what stands beside them the dark of the panel with a breath of it.
        let (inks, edge) = if play {
            let of = |ink: Color32, light: f32| mix(mix(ink, dark, 0.80), mix(ink, c::WHITE, light * h), k);
            ([of(RED[0], 0.06), of(RED[1], 0.10)], mix(RED[1], c::WHITE, 0.30).gamma_multiply(0.25 + 0.35 * k))
        } else if first {
            ([mix(Color32::from_rgb(122, 22, 40), RED[0], 0.10 * h + 0.12 * t), mix(Color32::from_rgb(64, 14, 26), RED[0], 0.08 * h + 0.10 * t)], RED[1].gamma_multiply(0.45 + 0.35 * t))
        } else {
            ([mix(dark, RED[0], 0.10 + 0.08 * h + 0.16 * t), mix(dark, RED[0], 0.02 + 0.05 * h + 0.08 * t)], mix(Color32::from_white_alpha(34), RED[1], 0.25 + 0.55 * t))
        };
        halo(p, r, round, RED[0], if first { 0.30 * k + 0.45 * t * breath } else { 0.50 * t * breath });
        plate(p, r, round, inks, !play);
        // AURIX's slants at its end, and the light of its upper half.
        if first {
            for (x, wide, light) in [(0.70f32, 0.075f32, 0.13f32), (0.82, 0.16, 0.09), (1.03, 0.05, 0.13)] {
                let m = slant_mesh(r.left() + r.width() * x, r.width() * wide, [r.top(), r.bottom()], [white_light(light * (0.35 + 0.65 * k)), white_light(0.02)]);
                p.add(within(&m, r, round));
            }
        }
        plate(p, r, round, [white_light(if play { 0.12 * k } else { 0.04 }), Color32::TRANSPARENT], true);
        // A light goes over it as it is picked.
        let gone = ease(ui, resp.id.with("light"), if on { 1.0 } else { 0.0 }, 0.6);
        if on && gone > 0.0 && gone < 1.0 {
            let wide = r.width() * 0.40;
            let m = sheen(r.left() - wide + (r.width() + 2.0 * wide) * smooth(gone), wide, [r.top(), r.bottom()], 0.26 * (gone * std::f32::consts::PI).sin());
            p.add(within(&m, r, round));
        }
        rim(p, r, round, edge, if play { 0.40 * k } else { 0.20 });
        ring_of(p, r, round, t * (0.6 + 0.4 * breath));
        // The chip: glass on PLAY, the red on the others.
        let low = r.height() < 60.0;
        let side = if low { 30.0 } else { 44.0 };
        let chip = Rect::from_center_size(pos2(r.left() + (r.height() - side) / 2.0 + side / 2.0, r.center().y), vec2(side, side));
        let turn = if low { 9.0 } else { 13.0 };
        let sign = if play {
            let of = |light: u8| Color32::from_white_alpha((f32::from(light) * (0.35 + 0.65 * k)) as u8);
            plate(p, chip, turn, [of(74), of(40)], true);
            rim(p, chip, turn, of(70), 0.30 * k);
            Color32::from_white_alpha((110.0 + 145.0 * k) as u8)
        } else {
            // (Beside the red one it is quiet until it is picked.)
            let full = if first { 1.0 } else { 0.30 + 0.70 * t.max(0.5 * h) } * if ready { 1.0 } else { 0.35 };
            plate(p, chip, turn, [mix(dark, RED[0], full), mix(dark, RED[1], full)], false);
            rim(p, chip, turn, Color32::from_white_alpha(26), 0.30 * full);
            if ready { c::WHITE } else { c::SUBTLE }
        };
        let o = chip.center();
        match line.what {
            What::Do(Act::Play) => {
                let a = side * 0.195;
                let shape = vec![o + vec2(-a * 0.72, -a), o + vec2(a * 1.08, 0.0), o + vec2(-a * 0.72, a)];
                // (Its corners round: the stroke is.)
                p.add(egui::Shape::convex_polygon(shape.clone(), sign, Stroke::new(side * 0.07, sign)));
                for at in shape {
                    p.circle_filled(at, side * 0.035, sign);
                }
            }
            What::Do(Act::Stop) => {
                p.rect_filled(Rect::from_center_size(o, vec2(side, side) * 0.36), CornerRadius::same(if low { 2 } else { 4 }), sign);
            }
            _ => drop(paint_text(ui, o, Align2::CENTER_CENTER, line.glyph, icon(side * 0.44), sign)),
        }
        // Its words, as one block on the middle.
        let x = chip.right() + if low { 11.0 } else { 15.0 };
        let room = r.right() - x - if low { 8.0 } else { 14.0 };
        let ink = if ready { c::WHITE } else { Color32::from_white_alpha(120) };
        let title = lines_of(ui, title, firm(size), ink, room, 1);
        let quiet = if play { Color32::from_rgb(255, 226, 222) } else { Color32::from_rgb(196, 176, 182) };
        let under = Some(under).filter(|w| !low && !w.is_empty()).map(|w| lines_of(ui, w, small(), if ready { mix(quiet, c::WHITE, 0.5 * t) } else { Color32::from_white_alpha(96) }, room, 1));
        let tall = title.size().y + under.as_ref().map_or(0.0, |u| u.size().y);
        let mut y = r.center().y - tall / 2.0 - if under.is_some() { 1.0 } else { 0.0 };
        let next = title.size().y;
        p.galley(pos2(x, y), title, ink);
        if let Some(under) = under {
            y += next;
            p.galley(pos2(x, y), under, ink);
        }
        resp.on_hover_text(if line.note.is_empty() { &line.title } else { &line.note }).clicked()
    }

    /// How far the shaders are, under the two buttons: a bar as wide as both, and its words. `k`: how much of it is there.
    fn mode_prep(&self, ui: &egui::Ui, r: Rect, low: bool, k: f32) {
        let Some(run) = &self.prep else { return };
        let p = ui.painter();
        let round = r.height() / 2.0;
        plate(p, r, round, [Color32::from_black_alpha((150.0 * k) as u8); 2], false);
        p.rect_stroke(r, CornerRadius::same(round as u8), Stroke::new(1.0, Color32::from_white_alpha((24.0 * k) as u8)), StrokeKind::Outside);
        let part = ease(ui, egui::Id::unique("mode_prep"), run.part(), 0.35).clamp(0.0, 1.0);
        let now = ui.input(|i| i.time) as f32;
        let known = run.state.phase != crate::prepare::Phase::Starting;
        // Until it can be told how far, a piece that goes along.
        let (from, to) = if known { (0.0, part) } else { ((now * 0.45).fract() * 1.3 - 0.3, (now * 0.45).fract() * 1.3) };
        let (from, to) = (from.max(0.0), to.min(1.0));
        if to > from {
            let full = Rect::from_min_max(pos2(r.left() + r.width() * from, r.top()), pos2((r.left() + r.width() * to).max(r.left() + r.width() * from + r.height()).min(r.right()), r.bottom()));
            halo(p, full, round, RED[0], 0.75 * k);
            plate(p, full, round, [RED[0].gamma_multiply(k), RED[1].gamma_multiply(k)], false);
            plate(p, full, round, [white_light(0.22 * k), Color32::TRANSPARENT], true);
            // A light along what is done.
            let wide = 150.0;
            let m = sheen(full.left() - wide + (full.width() + wide * 2.0) * (now * 0.45).fract(), wide, [r.top(), r.bottom()], 0.34 * k);
            p.add(within(&m, full, round.min(full.width() / 2.0)));
        }
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(40));
        // What is under way at its left, how far at its right.
        let y = r.bottom() + if low { 11.0 } else { 17.0 };
        let mut right = r.right();
        if known {
            let word = format!("{:.0}%", (run.part() * 100.0).floor());
            let f = firm(if low { 13.0 } else { 16.0 });
            right -= text_w(ui, &word, f.clone()) + 14.0;
            paint_text(ui, pos2(r.right(), y), Align2::RIGHT_CENTER, &word, f, c::WHITE.gamma_multiply(k));
        }
        let word = self.t(if run.stopping() { "prep_stopping" } else { "prep_title" });
        let g = lines_of(ui, word, if low { small() } else { strong() }, c::WHITE.gamma_multiply(k), right - r.left(), 1);
        let x = r.left() + g.size().x + 12.0;
        p.galley(pos2(r.left(), y - g.size().y / 2.0), g, c::WHITE);
        if right - x > 60.0 {
            let g = lines_of(ui, &self.prep_words(run), small(), c::MUTED.gamma_multiply(k), right - x, 1);
            p.galley(pos2(x, y - g.size().y / 2.0), g, c::MUTED);
        }
    }

    /// One of the first tab's tiles, its title `size` tall; whether it was clicked.
    fn mode_tile(&self, ui: &mut egui::Ui, r: Rect, n: usize, line: &Line, on: bool, [size, breath]: [f32; 2]) -> bool {
        let resp = ui.interact(r, egui::Id::unique(("mode_tile", n)), Sense::CLICK);
        let t = ease(ui, resp.id.with("on"), if on { 1.0 } else { 0.0 }, 0.14);
        let h = fade(ui, resp.id.with("over"), resp.hovered());
        let [a, b] = line.tones;
        let r = r.expand(2.0 * t);
        let p = ui.painter();
        halo(p, r, 16.0, a, t * (0.5 + 0.3 * breath));
        let dark = Color32::from_rgb(20, 20, 27);
        plate(p, r, 16.0, [mix(mix(dark, a, 0.12 + 0.08 * h), mix(dark, a, 0.66), t), mix(mix(dark, a, 0.03 + 0.05 * h), mix(dark, mix(a, b, 0.5), 0.34), t)], true);
        // Its colour as light, from behind its sign.
        p.add(within(&glow_mesh(r.min + vec2(38.3, 30.3), r.width() * 0.62, lit(mix(a, b, 0.4), 0.16 + 0.14 * t)), r, 16.0));
        rim(p, r, 16.0, mix(Color32::from_white_alpha(20), a.gamma_multiply(0.9), 0.35 + 0.65 * t.max(h * 0.6)), 0.12 + 0.12 * t);
        ring_of(p, r, 16.0, t * (0.6 + 0.4 * breath));
        let low = r.height() < 130.0;
        let side = if low { 32.0 } else { 40.0 };
        let chip = Rect::from_min_size(r.min + if low { vec2(14.0, 14.0) } else { vec2(18.0, 18.0) }, vec2(side, side));
        plate(p, chip, 11.0, [a, b], false);
        lip(p, chip, 11.0, 0.36);
        paint_text(ui, chip.center(), Align2::CENTER_CENTER, line.glyph, icon(side * 0.46), c::WHITE);
        let room = r.right() - 16.0 - chip.left();
        // What it has now, at the right of its sign.
        if let What::Pick { now, .. } = &line.what {
            let space = r.right() - 14.0 - chip.right() - 10.0;
            let w = (text_w(ui, now, small()) + 20.0).min(space);
            let tag = Rect::from_min_size(pos2(r.right() - 14.0 - w, chip.center().y - 11.0), vec2(w, 22.0));
            plate(ui.painter(), tag, 7.0, [Color32::from_black_alpha(if on { 90 } else { 110 }); 2], false);
            ui.painter().rect_stroke(tag, CornerRadius::same(7), Stroke::new(1.0, Color32::from_white_alpha(20)), StrokeKind::Inside);
            paint_cut(ui, pos2(tag.left() + 10.0, tag.center().y - 8.0), now, small(), c::WHITE, w - 18.0);
        }
        // The titles of all of them on one line across, however long the notes under them are.
        let rows = if low { 1 } else if r.height() < 158.0 { 2 } else { 3 };
        let title = lines_of(ui, &line.title, firm(size), c::WHITE, room, if low { 1 } else { 2 });
        let note = lines_of(ui, &line.note, small(), mix(Color32::from_rgb(168, 168, 182), c::WHITE, 0.7 * t), room, rows);
        let y = r.bottom() - if low { 12.0 } else { 14.0 } - ui.painter().layout_no_wrap("A".to_owned(), small(), c::WHITE).size().y * rows as f32;
        ui.painter().galley(pos2(chip.left(), y), note, c::WHITE);
        ui.painter().galley(pos2(chip.left(), y - title.size().y - 3.0), title, c::WHITE);
        resp.clicked()
    }

    /// The first tab's list over the rest: the quick choices, each with what it is.
    fn mode_sheet(&mut self, ui: &mut egui::Ui, s: Rect, line: &Line, breath: f32) {
        let (Some(at), What::Pick { labels, tips, at: has, .. }) = (self.mode.list, &line.what) else { return };
        let away = ui.interact(s, egui::Id::unique("mode_sheet"), Sense::CLICK).clicked();
        ui.painter().rect_filled(s, CornerRadius::ZERO, Color32::from_black_alpha(168));
        let step = if s.height() < 640.0 { 46.0 } else { 56.0 };
        let size = vec2(560.0f32.min(s.width() - 60.0), 130.0 + step * labels.len() as f32);
        let r = Rect::from_center_size(s.center(), size);
        let [a, b] = line.tones;
        halo(ui.painter(), r, 22.0, a, 1.0);
        plate(ui.painter(), r, 22.0, [mix(Color32::from_rgb(26, 26, 34), a, 0.18), Color32::from_rgb(18, 18, 24)], true);
        rim(ui.painter(), r, 22.0, mix(Color32::from_white_alpha(24), a, 0.4), 0.2);
        let x = r.left() + 28.0;
        let chip = Rect::from_min_size(pos2(x, r.top() + 22.0), vec2(34.0, 34.0));
        plate(ui.painter(), chip, 10.0, [a, b], false);
        lip(ui.painter(), chip, 10.0, 0.36);
        paint_text(ui, chip.center(), Align2::CENTER_CENTER, line.glyph, icon(16.0), c::WHITE);
        paint_text(ui, pos2(chip.right() + 14.0, chip.center().y), Align2::LEFT_CENTER, &line.title, firm(21.0), c::WHITE);
        let mut hit = None;
        for (n, label) in labels.iter().enumerate() {
            let o = Rect::from_min_size(pos2(r.left() + 18.0, r.top() + 70.0 + step * n as f32), vec2(r.width() - 36.0, step - 6.0));
            let resp = ui.interact(o, egui::Id::unique(("mode_choice", n)), Sense::CLICK);
            let t = fade(ui, resp.id, n == at);
            let h = fade(ui, resp.id.with("over"), resp.hovered());
            halo(ui.painter(), o, 12.0, a, t * 0.55 * breath);
            plate(ui.painter(), o, 12.0, [mix(Color32::from_white_alpha(10 + (10.0 * h) as u8), a, t), mix(Color32::from_white_alpha(8), mix(a, b, 0.8), t)], false);
            rim(ui.painter(), o, 12.0, Color32::from_white_alpha(14), 0.05 + 0.28 * t);
            // (Ways to start are done, not chosen: no mark.)
            let does = matches!(line.what, What::Pick { key: "start_as", .. });
            if !does {
                self.mode_dot(ui, pos2(o.left() + 22.0, o.center().y), *has == Some(n), n == at, line.tones);
            }
            paint_text(ui, pos2(o.left() + if does { 18.0 } else { 42.0 }, o.center().y), Align2::LEFT_CENTER, label, firm(15.5), mix(c::TEXT, c::WHITE, t));
            if resp.clicked() {
                hit = Some(n);
            }
        }
        if let Some(tip) = tips.get(at) {
            let g = lines_of(ui, tip, body(), c::MUTED, r.width() - 56.0, 2);
            ui.painter().galley(pos2(x, r.bottom() - 46.0), g, c::MUTED);
        }
        if let Some(n) = hit {
            self.mode.list = Some(n);
            self.mode_press(Key::Accept);
        } else if away {
            self.mode_press(Key::Back);
        }
    }

    /// The mark before a choice: the one there is, filled.
    fn mode_dot(&self, ui: &egui::Ui, at: egui::Pos2, has: bool, on: bool, tones: Tones) {
        let p = ui.painter();
        let ink = if on { c::WHITE } else { tones[1] };
        p.circle_stroke(at, 7.0, Stroke::new(1.6, if has { ink } else if on { c::WHITE.gamma_multiply(0.7) } else { c::SUBTLE }));
        if has {
            p.circle_filled(at, 4.0, ink);
        }
    }

    fn mode_rows(&mut self, ui: &mut egui::Ui, r: Rect, lines: &[Line], at: usize, breath: f32) {
        let push = self.pad.push();
        let area = egui::ScrollArea::vertical().id_salt(("mode_rows", self.mode.tab)).auto_shrink([false, false]).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
        // As tall as the room gives them; where they do not all fit, so that none is cut at its end.
        let whole = ((r.height() + ROW_GAP) / (56.0 + ROW_GAP)).floor().clamp(1.0, lines.len() as f32);
        let tall = ((r.height() + ROW_GAP) / whole - ROW_GAP).clamp(56.0, 72.0);
        let step = tall + ROW_GAP;
        let mut scrolled = 0.0;
        // What the mouse did: the row, and the way its value goes.
        let mut hit: Option<(usize, Option<bool>)> = None;
        let mut show = std::mem::take(&mut self.mode.show);
        ui.scope_builder(egui::UiBuilder::new().max_rect(r.expand(HALO)), |ui| {
            // (Its own fade is a band of one colour, seen over this page's light.)
            ui.spacing_mut().scroll.fade.strength = 0.0;
            let shown = area.show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.add_space(HALO);
                if push != 0.0 && ui.input(|i| i.focused) {
                    let far = push * push.abs() * 1500.0 * ui.input(|i| i.stable_dt).min(0.05);
                    ui.scroll_with_delta_animation(vec2(0.0, far), egui::style::ScrollAnimation::none());
                    ui.ctx().request_repaint();
                    show = false;
                }
                for (n, line) in lines.iter().enumerate() {
                    let (room, _) = ui.allocate_exact_size(vec2(ui.available_width(), step), Sense::empty());
                    let row = Rect::from_min_size(room.min + vec2(HALO, 0.0), vec2(room.width() - HALO * 2.0, tall));
                    let resp = ui.interact(row, egui::Id::unique(("mode_row", self.mode.tab, n)), Sense::CLICK);
                    if n == at && show {
                        ui.scroll_to_rect(row.expand2(vec2(0.0, step + HALO)), None);
                    }
                    // One on its way out of the page goes out like a light.
                    let seen = ((row.bottom().min(r.bottom()) - row.top().max(r.top())) / tall).clamp(0.0, 1.0);
                    let was = ui.opacity();
                    ui.multiply_opacity(seen * seen);
                    if let Some(way) = self.mode_row(ui, row, line, &resp, n == at, breath) {
                        hit = Some((n, Some(way)));
                    } else if resp.clicked() && hit.is_none() {
                        hit = Some((n, None));
                    }
                    ui.set_opacity(was);
                }
                ui.add_space(HALO - ROW_GAP);
            });
            scrolled = shown.state.clamped_offset().y;
        });
        // How far down it is, where there is more than the page shows.
        let hidden = (lines.len() as f32 - whole) * step;
        if hidden > 0.5 {
            let track = Rect::from_min_size(pos2(r.right() + 8.5, r.top() + 2.0), vec2(3.0, r.height() - 4.0));
            let long = track.height() * whole / lines.len() as f32;
            let top = track.top() + (track.height() - long) * (scrolled / hidden).clamp(0.0, 1.0);
            ui.painter().rect_filled(track, CornerRadius::same(2), Color32::from_white_alpha(16));
            ui.painter().rect_filled(Rect::from_min_size(pos2(track.left(), top), vec2(3.0, long)), CornerRadius::same(2), mix(lines[at].tones[0], c::WHITE, 0.2).gamma_multiply(0.6));
        }
        if let Some((n, way)) = hit
            && self.mode.stage == Stage::Here
        {
            let same = n == at;
            (self.mode.at[self.mode.tab], self.mode.list, self.mode.used_at) = (n, None, f64::INFINITY);
            match way {
                Some(on) => {
                    let cue = self.mode_step(&lines[n], on);
                    self.cue(cue);
                }
                None if same => self.mode_press(Key::Accept),
                None => self.cue(Cue::Move(n > at)),
            }
        }
    }

    /// One setting's row; the way its arrow was clicked, if one was.
    fn mode_row(&self, ui: &mut egui::Ui, row: Rect, line: &Line, resp: &egui::Response, on: bool, breath: f32) -> Option<bool> {
        let t = ease(ui, resp.id.with("on"), if on { 1.0 } else { 0.0 }, 0.13);
        let h = fade(ui, resp.id.with("over"), resp.hovered());
        let [a, b] = line.tones;
        let row = row.expand2(vec2(4.0, 1.5) * t);
        let p = ui.painter();
        // (Its choices open: they are what is picked.)
        let lead = if self.mode.list.is_some() { 0.45 } else { 1.0 };
        halo(p, row, 14.0, a, t * lead * (0.4 + 0.3 * breath));
        let rest = Color32::from_rgb(23, 23, 30);
        plate(p, row, 14.0, [mix(mix(rest, a, 0.04 + 0.08 * h), mix(rest, a, 0.54), t), mix(mix(rest, a, 0.01 + 0.05 * h), mix(rest, b, 0.18), t)], false);
        p.rect_stroke(row, CornerRadius::same(14), Stroke::new(1.0 + 0.5 * t, mix(Color32::from_white_alpha(18), mix(a, c::WHITE, 0.35 + 0.35 * breath), t * lead)), StrokeKind::Inside);
        lip(p, row, 14.0, 0.06 + 0.10 * t);
        let y = row.center().y;
        let chip = Rect::from_center_size(pos2(row.left() + 32.0, y), vec2(38.0, 38.0));
        plate(p, chip, 11.0, [mix(mix(rest, a, 0.30), a, t), mix(mix(rest, b, 0.20), b, t)], false);
        lip(p, chip, 11.0, 0.10 + 0.26 * t);
        paint_text(ui, chip.center(), Align2::CENTER_CENTER, line.glyph, icon(17.0), mix(mix(a, c::WHITE, 0.45), c::WHITE, t));
        let x = chip.right() + 15.0;
        let mut end = row.right() - 16.0;
        let mut way = None;
        if let What::Pick { values, at: Some(at), now, .. } = &line.what
            && *values == ["off", "on"]
        {
            // On or off: a switch, with its word before it.
            let lit = ease(ui, resp.id.with("switch"), *at as f32, 0.14);
            let pill = Rect::from_min_size(pos2(end - 46.0, y - 13.0), vec2(46.0, 26.0));
            let word = text_w(ui, now, title_font());
            let r = ui.interact(Rect::from_min_max(pos2(pill.left() - word - 14.0, pill.top()), pill.max), resp.id.with(0usize), Sense::CLICK);
            let p = ui.painter();
            let off = mix(Color32::from_rgb(46, 46, 57), Color32::from_black_alpha(120), t);
            plate(p, pill, 13.0, [mix(off, mix(a, c::WHITE, 0.10 * t), lit), mix(off, mix(b, c::WHITE, 0.10 * t), lit)], false);
            p.rect_stroke(pill, CornerRadius::same(13), Stroke::new(1.0, Color32::from_white_alpha(28 + (34.0 * t.max(if r.hovered() { 1.0 } else { 0.0 })) as u8)), StrokeKind::Inside);
            let knob = pos2(pill.left() + 13.0 + 20.0 * lit, y);
            p.circle_filled(knob + vec2(0.0, 1.0), 9.5, Color32::from_black_alpha(70));
            p.circle_filled(knob, 9.0, mix(Color32::from_rgb(176, 176, 190), c::WHITE, lit.max(t)));
            paint_text(ui, pos2(pill.left() - 12.0, y), Align2::RIGHT_CENTER, now, title_font(), mix(mix(c::MUTED, c::TEXT, lit), c::WHITE, t));
            if r.clicked() {
                way = Some(*at == 0);
            }
            end = pill.left() - word - 24.0;
        } else if let What::Pick { values, at, now, .. } = &line.what {
            // The value between its two arrows, always the same width apart from the edge.
            let room = (row.width() * 0.44).min(290.0);
            let well = Rect::from_min_max(pos2(end - room, y - 19.0), pos2(end, y + 19.0));
            plate(ui.painter(), well, 11.0, [Color32::from_black_alpha(92 + (30.0 * t) as u8); 2], false);
            ui.painter().rect_stroke(well, CornerRadius::same(11), Stroke::new(1.0, Color32::from_white_alpha(14 + (14.0 * t) as u8)), StrokeKind::Inside);
            let (less, more) = (at.is_none_or(|n| n > 0), at.is_none_or(|n| n + 1 < values.len()));
            for (k, (left, glyph, can)) in [(well.left() + 2.0, "\u{E76B}", less), (well.right() - 28.0, "\u{E76C}", more)].into_iter().enumerate() {
                let arrow = Rect::from_min_size(pos2(left, well.top()), vec2(26.0, well.height()));
                let r = ui.interact(arrow, resp.id.with(k), Sense::CLICK);
                // A small button of its own, on the row that is picked.
                let k_on = if can { t.max(if r.hovered() { 1.0 } else { 0.0 }) } else { 0.0 };
                if k_on > 0.0 {
                    let key = Rect::from_center_size(arrow.center() + vec2(if k == 0 { 2.0 } else { -2.0 }, 0.0), vec2(26.0, 28.0));
                    plate(ui.painter(), key, 8.0, [Color32::from_white_alpha((34.0 * k_on) as u8), Color32::from_white_alpha((18.0 * k_on) as u8)], true);
                }
                let ink = if can { mix(c::MUTED, mix(b, c::WHITE, 0.4), t.max(if r.hovered() { 1.0 } else { 0.0 })) } else { Color32::from_rgb(58, 58, 68) };
                paint_text(ui, arrow.center() + vec2(if k == 0 { 2.0 } else { -2.0 }, 0.0), Align2::CENTER_CENTER, glyph, icon(11.5), ink);
                if r.clicked() {
                    way = Some(k == 1);
                }
            }
            let mid = Rect::from_min_max(pos2(well.left() + 34.0, well.top()), pos2(well.right() - 34.0, well.bottom()));
            let w = text_w(ui, now, title_font()).min(mid.width());
            paint_cut(ui, pos2(mid.center().x - w / 2.0, y - 13.5), now, title_font(), mix(c::TEXT, c::WHITE, t), mid.width());
            // Where among its choices it is.
            if let Some(at) = at {
                let track = Rect::from_center_size(pos2(mid.center().x, well.bottom() - 7.5), vec2(mid.width() * 0.8, 3.0));
                let n = values.len();
                let dim = Color32::from_white_alpha(30);
                let ink = mix(mix(a, b, 0.5), c::WHITE, 0.15 * t);
                if n <= 9 {
                    let w = ((track.width() + 3.0) / n as f32 - 3.0).min(22.0);
                    let left = track.center().x - (w * n as f32 + 3.0 * (n as f32 - 1.0)) / 2.0;
                    for k in 0..n {
                        ui.painter().rect_filled(Rect::from_min_size(pos2(left + (w + 3.0) * k as f32, track.top()), vec2(w, 3.0)), CornerRadius::same(1), if k == *at { ink } else { dim });
                    }
                } else {
                    let k = *at as f32 / (n - 1) as f32;
                    ui.painter().rect_filled(track, CornerRadius::same(1), dim);
                    ui.painter().rect_filled(Rect::from_min_size(track.min, vec2(track.width() * k, 3.0)), CornerRadius::same(1), ink);
                    ui.painter().circle_filled(pos2(track.left() + track.width() * k, track.center().y), 4.0, mix(ink, c::WHITE, 0.4));
                }
            }
            end = well.left() - 12.0;
        }
        let g = lines_of(ui, &line.title, font(15.0, "semibold"), mix(c::TEXT, c::WHITE, t), end - x, 2);
        ui.painter().galley(pos2(x, y - g.size().y / 2.0), g, c::WHITE);
        way
    }

    /// Beside the rows: what the picked one does, its choices, and what the settings cost.
    fn mode_side(&mut self, ui: &mut egui::Ui, r: Rect, line: &Line, tones: Tones) {
        let [a, b] = tones;
        plate(ui.painter(), r, 18.0, [mix(Color32::from_rgb(24, 24, 32), a, 0.08), Color32::from_rgb(18, 18, 24)], true);
        let low = r.height() < 330.0;
        // The band at its top: the setting's name over its large sign; in the pad's own tab, the pad.
        let live = if self.mode.tab == 4 && !low { self.pad.shown() } else { None };
        let band = Rect::from_min_size(r.min, vec2(r.width(), if live.is_some() { (r.height() * 0.44).clamp(170.0, 260.0) } else if low { 58.0 } else { 88.0 }));
        let p = ui.painter().with_clip_rect(band);
        // (Its lower corners are cut away by the clip: square.)
        plate(&p, Rect::from_min_max(band.min, band.max + vec2(0.0, 24.0)), 18.0, [mix(a, Color32::from_rgb(18, 18, 24), 0.22), mix(b, Color32::from_rgb(18, 18, 24), 0.42)], false);
        for (n, (wide, k)) in [(40.0f32, 0.16f32), (18.0, 0.12), (64.0, 0.07)].iter().enumerate() {
            let m = slant_mesh(band.right() - 20.0 - n as f32 * 74.0, *wide, [band.top(), band.bottom()], [white_light(*k), white_light(k * 0.3)]);
            p.add(within(&m, Rect::from_min_max(band.min, band.max + vec2(0.0, 24.0)), 18.0));
        }
        rim(ui.painter(), r, 18.0, Color32::from_white_alpha(22), 0.30);
        let mut y = band.bottom() + 16.0;
        let inner = r.shrink2(vec2(24.0, 20.0));
        if let Some(shown) = live {
            glow(&p, band.center(), band.width() * 0.5, Color32::from_black_alpha(120));
            let wide = ((band.height() - 58.0) * 1.5).min(band.width() - 60.0);
            self.mode.pictures.pad(ui, band.center() - vec2(0.0, 16.0), wide, &shown, c::WHITE);
            let g = lines_of(ui, self.t("pad_try"), strong(), c::WHITE, band.width() - 40.0, 1);
            ui.painter().galley(pos2(band.center().x - g.size().x / 2.0, band.bottom() - 30.0), g, c::WHITE);
            let title = lines_of(ui, &line.title, firm(19.0), c::WHITE, inner.width(), 2);
            ui.painter().galley(pos2(inner.left(), y), title.clone(), c::WHITE);
            y += title.size().y + 6.0;
        } else {
            let side = if low { 32.0 } else { 44.0 };
            let chip = Rect::from_min_size(pos2(inner.left() - 4.0, band.center().y - side / 2.0), vec2(side, side));
            plate(&p, chip, 12.0, [Color32::from_white_alpha(58), Color32::from_white_alpha(30)], true);
            lip(&p, chip, 12.0, 0.30);
            paint_text(ui, chip.center(), Align2::CENTER_CENTER, line.glyph, icon(side * 0.47), c::WHITE);
            let x = chip.right() + 14.0;
            let title = lines_of(ui, &line.title, firm(if low { 16.0 } else { 19.5 }), c::WHITE, band.right() - 18.0 - x, 2);
            ui.painter().galley(pos2(x, band.center().y - title.size().y / 2.0), title, c::WHITE);
        }
        // The cost, at the panel's foot, where a setting changes it.
        let mut foot = inner.bottom();
        if matches!(self.mode.tab, 2 | 3) && r.height() > 300.0 {
            foot = self.mode_cost(ui, inner, r.height() > 440.0) - 12.0;
        }
        let What::Pick { labels, at, .. } = &line.what else { return };
        // As much of the note as leaves three choices their place.
        const STEP: f32 = 34.0;
        let spare = foot - y - labels.len().min(3) as f32 * STEP - 40.0;
        let rows = (spare / 18.0).floor().max(1.0) as usize;
        if !line.note.is_empty() {
            let note = lines_of(ui, &line.note, body(), Color32::from_rgb(190, 190, 202), inner.width(), rows);
            ui.painter().galley(pos2(inner.left(), y), note.clone(), c::MUTED);
            y += note.size().y + 14.0;
        }
        paint_text(ui, pos2(inner.left(), y), Align2::LEFT_TOP, &self.t("pad_options").to_uppercase(), firm(11.0), mix(a, c::WHITE, 0.45));
        if let Some(n) = self.mode.list.or(*at) {
            paint_text(ui, pos2(inner.right(), y), Align2::RIGHT_TOP, &format!("{} / {}", n + 1, labels.len()), firm(11.0), c::MUTED);
        }
        y += 21.0;
        let fit = (((foot - y) / STEP).floor().max(1.0) as usize).min(labels.len());
        // Those around the one that counts.
        let about = self.mode.list.or(*at).unwrap_or(0);
        let from = about.saturating_sub(fit / 2).min(labels.len() - fit);
        let mut hit = None;
        for (k, label) in labels.iter().enumerate().skip(from).take(fit) {
            let o = Rect::from_min_size(pos2(inner.left() - 10.0, y), vec2(inner.width() + 20.0, STEP - 3.0));
            let resp = ui.interact(o, egui::Id::unique(("mode_choice", k)), Sense::CLICK);
            let (has, picked) = (*at == Some(k), self.mode.list == Some(k));
            if picked {
                halo(ui.painter(), o, 10.0, a, 0.5);
                plate(ui.painter(), o, 10.0, [a, mix(a, b, 0.8)], false);
                lip(ui.painter(), o, 10.0, 0.30);
            } else if has || resp.hovered() {
                plate(ui.painter(), o, 10.0, [a.gamma_multiply(0.26), b.gamma_multiply(0.08)], false);
            }
            self.mode_dot(ui, pos2(o.left() + 18.0, o.center().y), has, picked, tones);
            paint_cut(ui, pos2(o.left() + 36.0, o.center().y - 9.5), label, if has { strong() } else { body() }, if has || picked { c::WHITE } else { c::MUTED }, o.width() - 60.0);
            if resp.clicked() {
                hit = Some(k);
            }
            // More of them, past this end.
            let more = if k == from && from > 0 { "\u{E70E}" } else if k + 1 == from + fit && from + fit < labels.len() { "\u{E70D}" } else { "" };
            if !more.is_empty() {
                paint_text(ui, pos2(o.right() - 14.0, o.center().y), Align2::CENTER_CENTER, more, icon(10.0), mix(a, c::WHITE, 0.5));
            }
            y += STEP;
        }
        if let Some(k) = hit
            && self.mode.stage == Stage::Here
        {
            self.mode_set(line, k);
            self.mode.list = None;
            self.cue(Cue::Accept);
        }
    }

    /// The frame rate expected and the video memory, at the foot of `r`: as two dials where there is room (`tall`); its top.
    fn mode_cost(&self, ui: &egui::Ui, r: Rect, tall: bool) -> f32 {
        let vram = self.hw.as_ref().map_or(0.0, |h| h.vram_gb);
        let fit = perf::vram_fit(&self.s, vram, self.screen(), self.has_ray_tracing());
        let est = self.estimate().map(|e| e.shown());
        let known = fit.verdict != perf::Verdict::Unknown;
        let good = |k: u8| match k {
            0 => [Color32::from_rgb(8, 168, 118), Color32::from_rgb(112, 222, 96)],
            1 => [Color32::from_rgb(255, 146, 24), Color32::from_rgb(255, 210, 60)],
            _ => [Color32::from_rgb(220, 24, 44), Color32::from_rgb(255, 92, 72)],
        };
        let fps = est.map_or_else(|| "—".to_owned(), |(x, y)| format!("{x:.0}–{y:.0}"));
        let mean = est.map_or(0.0, |(x, y)| (x + y) as f32 / 2.0);
        let fps_tone = good(if mean >= 50.0 { 0 } else { 1 + u8::from(mean < 30.0) });
        let memory_tone = good(match fit.verdict {
            perf::Verdict::Tight => 1,
            perf::Verdict::Over => 2,
            _ => 0,
        });
        let top_fps = self.hw.as_ref().map_or(60.0, |h| h.hz as f32).max(60.0);
        let parts = [("fps", mean / top_fps), ("vram", if known { (fit.total / fit.budget.max(0.1)) as f32 } else { 0.0 })];
        let [fps_part, memory_part] = parts.map(|(id, v)| ease(ui, egui::Id::unique(("mode_dial", id)), v.clamp(0.0, 1.0), 0.3));
        let top = r.bottom() - if tall { 116.0 } else { 62.0 };
        ui.painter().hline(r.x_range(), top, Stroke::new(1.0, Color32::from_white_alpha(22)));
        if !tall {
            let memory = if known { format!("{} / {} GB", self.dec(fit.total, 1), self.dec(fit.budget, 1)) } else { "—".to_owned() };
            for (word, value, tone, y) in [("perf_est", &fps, fps_tone, top + 14.0), ("perf_vram", &memory, memory_tone, top + 40.0)] {
                let left = paint_text(ui, pos2(r.right(), y), Align2::RIGHT_TOP, value, strong(), tone[1]).left();
                paint_cut(ui, pos2(r.left(), y), self.t(word), body(), c::MUTED, left - r.left() - 12.0);
            }
            return top;
        }
        let memory = if known { self.dec(fit.total, 1) } else { "—".to_owned() };
        let of = if known { format!("/ {} GB", self.dec(fit.budget, 1)) } else { "GB".to_owned() };
        for (n, (word, value, unit, part, tone)) in [("perf_est", fps, "FPS".to_owned(), fps_part, fps_tone), ("perf_vram", memory, of, memory_part, memory_tone)].into_iter().enumerate() {
            let half = r.width() / 2.0;
            let mid = pos2(r.left() + half * (n as f32 + 0.5), top + 82.0);
            let radius = 58.0f32.min(half * 0.44);
            arc(ui.painter(), mid, radius, 10.0, part, tone);
            paint_text(ui, mid - vec2(0.0, 19.0), Align2::CENTER_CENTER, &value, firm(20.0), c::WHITE);
            paint_text(ui, mid - vec2(0.0, 1.0), Align2::CENTER_CENTER, &unit, small(), c::MUTED);
            let word = self.t(word);
            let w = text_w(ui, word, small()).min(half - 8.0);
            paint_cut(ui, pos2(mid.x - w / 2.0, top + 97.0), word, small(), Color32::from_rgb(190, 190, 202), half - 8.0);
        }
        top
    }

    /// The line at the foot: what the buttons do here.
    fn mode_hints(&self, ui: &egui::Ui, r: Rect, side: f32, make: Make, line: &Line) {
        ui.painter().rect_filled(r, CornerRadius::ZERO, Color32::from_black_alpha(96));
        ui.painter().hline(r.x_range(), r.top() + 0.5, Stroke::new(1.0, Color32::from_white_alpha(20)));
        let open = self.mode.list.is_some();
        let pick = matches!(line.what, What::Pick { .. }) && self.mode.tab != 0;
        let y = r.center().y;
        // The way out, at the right: the middle button, twice.
        let mut right = r.right() - side;
        if !open {
            let word = self.t(if crate::pad::is_over_the_game() { "pad_to_game" } else { "pad_normal" });
            right -= text_w(ui, word, body());
            paint_text(ui, pos2(right, y), Align2::LEFT_CENTER, word, body(), c::TEXT);
            let twice = text_w(ui, "2×", strong());
            right -= twice + 9.0;
            paint_text(ui, pos2(right, y), Align2::LEFT_CENTER, "2×", strong(), c::WHITE);
            right -= 28.0;
            pad_cap(ui, pos2(right, y), make, Key::Home, 1.0);
        }
        let hints: [(bool, Key, &str); 5] = [
            (true, Key::Accept, "pad_select"),
            (pick && !open, Key::Right, "pad_change"),
            (open || self.mode.tab != 0 || crate::pad::is_over_the_game(), Key::Back, "pad_back"),
            (!open && !self.game_was_running, Key::Start, "play"),
            (!open && !self.mode_with_game(), Key::Full, if self.mode.full { "pad_window" } else { "pad_full" }),
        ];
        let mut x = r.left() + side;
        for (_, key, word) in hints.iter().filter(|h| h.0) {
            let word = self.t(word);
            if x + 78.0 + text_w(ui, word, body()) > right - 12.0 {
                break;
            }
            x += pad_cap(ui, pos2(x, y), make, *key, 1.0) + 8.0;
            x = paint_text(ui, pos2(x, y), Align2::LEFT_CENTER, word, body(), c::TEXT).right() + 24.0;
        }
    }

    /// The presentation over all of it: the pad's card, the symbol coming together, the name and the stroke, and the page
    /// under it shown.
    pub(super) fn presentation(&mut self, ui: &mut egui::Ui, s: Rect, mark: egui::Pos2, now: f64) {
        let Stage::Coming { since, whole } = self.mode.stage else { return };
        let e = ((now - since) as f32).clamp(0.0, 60.0);
        // Nothing under it is pressed; a click ends it, as a button does.
        if ui.interact(s, egui::Id::unique("mode_skip"), Sense::CLICK).clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape) || i.key_pressed(egui::Key::Enter)) {
            self.mode_press(Key::Accept);
            return;
        }
        let reveal = REVEAL[usize::from(whole)];
        let gone = smooth((e - reveal) / REVEAL_LONG);
        let dark = if self.mode.full { 1.0 } else { smooth(e / 0.3) };
        ui.painter().rect_filled(s, CornerRadius::ZERO, c::FRAME.gamma_multiply(dark * (1.0 - gone)));
        if gone >= 1.0 {
            return;
        }
        let mid = pos2(s.center().x, s.top() + s.height() * 0.43);
        self.presentation_card(ui, mid, e, if whole { CARD } else { reveal });
        if !whole {
            return;
        }
        let tall = (s.height() * 0.25).clamp(120.0, 210.0);
        if e < CARD {
            // (Its pictures are made while nothing moves.)
            if e > 0.55 {
                self.symbol_texture(ui.ctx(), tall);
                self.presentation_logo(ui, mid, tall, 0.0, 0.0);
            }
            return;
        }
        let p = ui.painter().clone();
        let stay = 1.0 - gone;
        // The slants pass behind it, gathering speed towards the moment it is whole.
        for (n, (wide, k, pace)) in [(90.0f32, 0.16f32, 1.0f32), (34.0, 0.24, 1.35), (150.0, 0.08, 0.8), (22.0, 0.3, 1.7), (60.0, 0.12, 1.15)].iter().enumerate() {
            let way = ((e - CARD - n as f32 * 0.13) / (WHOLE - CARD)).max(0.0) * pace;
            let x = s.left() - 170.0 + (s.width() + 900.0) * way.powf(1.7);
            let near = smooth((e - CARD + 0.1) / 0.3) * (1.0 - smooth((e - WHOLE) / 0.5));
            let ink = [RED[0], VIOLET[0], RED[0], BLUE[1], RED[1]][n];
            slant(&p, x, *wide, s.top(), s.bottom(), lit(ink, k * near), lit(ink, k * near * 0.15));
        }
        // From the symbol's own measure to the window's, `at` its middle.
        let place = |[x, y]: [f32; 2]| vec2(x - SYMBOL_BOX[0] - SYMBOL_BOX[2] / 2.0, y - SYMBOL_BOX[1] - SYMBOL_BOX[3] / 2.0) * (tall / SYMBOL_BOX[3]);
        let since_whole = e - WHOLE;
        let warm = LOCKS.iter().map(|l| smooth((e - l) / 0.12) * 0.25).sum::<f32>();
        glow(&p, mid, tall * 1.7, lit(RED[0], 0.20 * warm * stay * (0.9 + 0.1 * (e * 5.0).sin())));
        if since_whole < 0.0 {
            // Where each piece comes from, and how it is turned.
            const FROM: [([f32; 2], f32); 4] = [([-560.0, 190.0], -0.9), ([560.0, -170.0], 1.0), ([-330.0, 390.0], 1.3), ([430.0, 350.0], -1.1)];
            for (n, ((points, ink), lock)) in SYMBOL.iter().zip(LOCKS).enumerate() {
                let f = (e - (lock - FLIGHT)) / FLIGHT;
                if f <= 0.0 {
                    continue;
                }
                let middle = points.iter().fold(egui::Vec2::ZERO, |all, q| all + place(*q)) / points.len() as f32;
                let (from, turn) = FROM[n];
                let ink = Color32::from_rgb(ink[0], ink[1], ink[2]);
                // The piece itself, and where it was just before, fainter.
                for (ghost, k) in [(0.16, 0.08), (0.11, 0.12), (0.055, 0.2), (0.0, 1.0)] {
                    let g = (f - ghost).clamp(0.0, 1.0);
                    if (f >= 1.0 && ghost > 0.0) || g <= 0.0 {
                        continue;
                    }
                    let left = 1.0 - g * g * (2.2 - 1.2 * g);
                    let (sin, cos) = (turn * left).sin_cos();
                    let size = 1.0 + 0.9 * left;
                    let at = mid + middle + vec2(from[0], from[1]) * left * (s.width() / 1080.0).min(1.4);
                    let shape = points.iter().map(|q| {
                        let v = (place(*q) - middle) * size;
                        at + vec2(v.x * cos - v.y * sin, v.x * sin + v.y * cos)
                    });
                    p.add(egui::Shape::convex_polygon(shape.collect(), ink.gamma_multiply(k * smooth(g * 2.5)), Stroke::NONE));
                }
                let hit = e - lock;
                if hit >= 0.0 {
                    // It locks: white for a moment, a light and some sparks.
                    let flash = (-hit * 13.0).exp();
                    p.add(egui::Shape::convex_polygon(points.iter().map(|q| mid + place(*q)).collect(), white_light(flash * 0.7), Stroke::NONE));
                    glow(&p, mid + middle, tall * 0.8, lit(RED[0], flash * 0.8));
                    for spark in 0..7 {
                        let a = 0.7 + n as f32 * 1.9 + spark as f32 * 0.897;
                        let way = vec2(a.cos(), a.sin());
                        let far = tall * (0.30 + 0.12 * (spark % 3) as f32) * (1.0 - (-hit * 9.0).exp()) + tall * 0.12;
                        let long = tall * 0.11 * flash;
                        p.line_segment([mid + middle + way * far, mid + middle + way * (far + long)], Stroke::new(1.6, white_light(flash * 0.85)));
                    }
                }
            }
        } else {
            // Whole: a ring and a streak of light go out from it, and it stands.
            let burst = since_whole / 0.75;
            if burst < 1.0 {
                let out = 1.0 - (1.0 - burst).powi(3);
                ring(&p, mid, tall * 0.45 + s.width() * 0.42 * out, tall * 0.42, lit(RED[0], (1.0 - burst).powi(2) * smooth(burst / 0.22) * 0.6));
            }
            let streak = (-since_whole * 5.0).exp();
            let half = s.width() * (0.16 + 0.5 * (1.0 - streak));
            let mut m = egui::Mesh::default();
            for (at, k) in [(vec2(-half, 0.0), 0.0), (vec2(0.0, -tall * 0.028), 1.0), (vec2(half, 0.0), 0.0), (vec2(0.0, tall * 0.028), 1.0)] {
                m.colored_vertex(mid + at, white_light(k * streak * 0.8));
            }
            m.add_triangle(0, 1, 3);
            m.add_triangle(1, 2, 3);
            p.add(m);
            // It gives the name its place, and then goes to its own at the page's top.
            let aside = self.presentation_logo(ui, mid, tall, since_whole, (1.0 - gone * 2.2).max(0.0));
            let at = (mid + vec2(aside, 0.0)).lerp(mark, gone);
            let height = egui::lerp(tall..=MARK_H, gone);
            let (texture, size) = self.symbol_texture(ui.ctx(), tall);
            p.image(texture, Rect::from_center_size(at, size * (height / tall)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            let flash = (-since_whole * 9.0).exp();
            if flash > 0.02 {
                for (points, _) in &SYMBOL {
                    p.add(egui::Shape::convex_polygon(points.iter().map(|q| at + place(*q)).collect(), white_light(flash * 0.6), Stroke::NONE));
                }
                glow(&p, mid, tall * 1.6, lit(RED[0], flash * 0.45));
            }
        }
        // How to go past it.
        let shown = smooth((e - CARD) / 0.3) * (1.0 - smooth((e - reveal + 0.3) / 0.3));
        ui.scope(|ui| {
            ui.set_opacity(shown * 0.8);
            let word = self.t("pad_skip");
            let x = s.right() - 34.0 - text_w(ui, word, body());
            let y = s.bottom() - 34.0;
            paint_text(ui, pos2(x, y), Align2::LEFT_CENTER, word, body(), c::MUTED);
            pad_cap(ui, pos2(x - 30.0, y), self.pad.make(), Key::Accept, 1.0);
        });
    }

    /// The whole logo about `mid`, `since` the symbol is: the name comes letter by letter, rising, and the stroke is drawn under
    /// all of it. How far aside the symbol has gone for them.
    fn presentation_logo(&mut self, ui: &egui::Ui, mid: egui::Pos2, tall: f32, since: f32, stay: f32) -> f32 {
        let k = tall / SYMBOL_BOX[3];
        let size = tall * 0.47;
        let f = display(size);
        let letters: Vec<(String, Color32, f32)> = "AURIX RX".chars().enumerate().map(|(n, l)| (l.to_string(), if n > 5 { c::ACCENT } else { c::TEXT }, if l == ' ' { size * 0.26 } else { text_w(ui, &l.to_string(), f.clone()) })).collect();
        let name_w = letters.iter().map(|l| l.2).sum::<f32>();
        let (mark_w, gap) = (SYMBOL_BOX[2] * k, tall * 0.02);
        let all = mark_w + gap + name_w;
        let aside = (mark_w - all) / 2.0;
        let t = smooth((since - 0.10) / 0.42);
        // The stroke first: it is under the letters.
        let line = Rect::from_min_size(pos2(mid.x - all / 2.0 - tall * 0.03, mid.y + tall * 0.17), vec2(all + tall * 0.10, tall * 0.50));
        let drawn = smooth((since - 0.38) / 0.40);
        let p = ui.painter().clone();
        self.stroke(&p, line, drawn, Color32::WHITE.gamma_multiply(stay.min(drawn * 50.0)));
        if drawn > 0.0 && drawn < 1.0 {
            // The light at its end.
            let tip = pos2(line.left() + line.width() * drawn, line.bottom() - line.height() * (0.10 + 0.88 * drawn));
            glow(&p, tip, tall * 0.30, white_light(0.55 * stay));
            glow(&p, tip, tall * 0.75, lit(RED[0], 0.7 * stay));
        }
        // The letters, on a line that rises as the stroke does.
        const RISE: f32 = -0.062;
        let mut x = mid.x - all / 2.0 + mark_w + gap;
        let first = x;
        for (n, (letter, ink, w)) in letters.iter().enumerate() {
            let k = smooth((since - 0.20 - 0.04 * n as f32) / 0.28);
            if k > 0.0 && stay > 0.0 {
                let g = p.layout_no_wrap(letter.clone(), f.clone(), *ink);
                let at = pos2(x + tall * 0.35 * (1.0 - k), mid.y - tall * 0.26 + (x - first) * RISE);
                p.add(egui::epaint::TextShape::new(at, g, *ink).with_angle(RISE).with_opacity_factor(k * stay));
            }
            x += w;
        }
        let k = smooth((since - 0.72) / 0.25) * stay;
        paint_text(ui, pos2(mid.x, mid.y + tall * 0.92), Align2::CENTER_CENTER, &self.t("pad_mode").to_uppercase(), firm(15.0), c::TEXT.gamma_multiply(k * 0.9));
        aside * t
    }

    /// The pad that is known: its picture, its name and its battery.
    fn presentation_card(&mut self, ui: &mut egui::Ui, mid: egui::Pos2, e: f32, until: f32) {
        let (come, go) = (smooth(e / 0.3), smooth((e - until + 0.05) / 0.22));
        let k = come * (1.0 - go);
        if k <= 0.0 {
            return;
        }
        ui.scope(|ui| {
            ui.set_opacity(k);
            let o = mid + vec2(0.0, 16.0 * (1.0 - come) - 14.0 * go);
            let at = o - vec2(0.0, 62.0);
            glow(ui.painter(), at, 330.0, lit(RED[0], 0.34));
            let shown = self.pad.shown();
            match shown {
                Some(p) => {
                    // Its light comes on.
                    self.mode.pictures.pad(ui, at, 270.0, &Shown { held: 0, sticks: [0; 4], ..p }, RED[0].gamma_multiply(smooth((e - 0.25) / 0.3)));
                }
                None => drop(paint_text(ui, at, Align2::CENTER_CENTER, "\u{E7FC}", icon(120.0), c::WHITE)),
            }
            paint_text(ui, o + vec2(0.0, 62.0), Align2::CENTER_CENTER, self.t(if shown.is_some() { "pad_found" } else { "pad_mode" }), firm(27.0), c::WHITE);
            if let Some(p) = shown {
                self.mode_pad_words(ui, o + vec2(0.0, 104.0), f32::INFINITY, p);
            }
        });
    }
}
