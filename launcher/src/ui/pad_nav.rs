//! AURIX 0.4.32: a pad in the launcher's window. In the usual version it is nothing but the way into the version for it: its
//! middle button pressed twice, which is also the way out. There (`ui/pad_mode.rs`) its presses are that version's own,
//! and here is what is left: the questions over it, answered by where their buttons are, and what is said of the pad.

use super::*;
use crate::pad::{Battery, Charge, Event, Key, Make, Model, Pads, Shown};
use crate::sound::{self, Cue};
use std::time::{Duration, Instant};

/// A control of a question the pad can stop at.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Stop {
    id: egui::Id,
    rect: Rect,
}

#[derive(Default)]
pub(super) struct PadNav {
    pads: Pads,
    /// The pad is what is used now: no pointer, and a ring on a question's picked button.
    pub(super) on: bool,
    model: Model,
    at: Option<egui::Id>,
    over: bool,
    close_lists: bool,
    low_told: bool,
    /// There is one; and since when the note of the two presses goes by for it (none: it went by).
    here: bool,
    pub(super) hint: Option<f64>,
    /// It asked for its version with another window in front, at this time.
    pub(super) come: Option<Instant>,
}

impl PadNav {
    pub(super) fn make(&self) -> Make {
        self.model.make()
    }

    /// The pad in use, its battery and what it holds.
    pub(super) fn shown(&self) -> Option<Shown> {
        self.pads.shown()
    }

    /// How far the right stick is pushed.
    pub(super) fn push(&self) -> f32 {
        self.pads.scroll()
    }
}

/// The one of `stops` the way `key` from `from`: up and down by rows, the nearest of the next one; left and right only along
/// the row.
fn next(from: Rect, key: Key, stops: &[Stop]) -> Option<Stop> {
    let gap = |a: egui::Rangef, b: egui::Rangef| (a.min - b.max).max(b.min - a.max).max(0.0);
    let (here, up) = (from.center(), matches!(key, Key::Up));
    if matches!(key, Key::Up | Key::Down) {
        // How far a control's near edge is, that way; and its middle.
        let edge = |r: Rect| if up { here.y - r.bottom() } else { r.top() - here.y };
        let middle = |r: Rect| if up { here.y - r.center().y } else { r.center().y - here.y };
        let ahead = || stops.iter().filter(|s| edge(s.rect) >= 0.0 && middle(s.rect) > 2.0);
        let near = ahead().min_by(|a, b| edge(a.rect).total_cmp(&edge(b.rect)))?;
        let row = middle(near.rect);
        let aside = |s: &Stop| (gap(s.rect.x_range(), from.x_range()), (s.rect.center().x - here.x).abs());
        ahead().filter(|s| edge(s.rect) <= row).min_by(|a, b| aside(a).partial_cmp(&aside(b)).unwrap_or(std::cmp::Ordering::Equal)).copied()
    } else {
        let left = matches!(key, Key::Left);
        let ahead = |r: Rect| if left { here.x - r.center().x } else { r.center().x - here.x };
        stops
            .iter()
            .filter(|s| ahead(s.rect) > 2.0 && gap(s.rect.y_range(), from.y_range()) == 0.0)
            .min_by(|a, b| ahead(a.rect).total_cmp(&ahead(b.rect)))
            .copied()
    }
}

/// The controls of the question or the list over the rest, if there is one (`last`: as the pass before had them).
fn stops(ctx: &egui::Context, last: bool) -> Option<Vec<Stop>> {
    let modal = ctx.memory(|m| m.top_modal_layer());
    let lists = egui::Popup::is_any_open(ctx);
    if modal.is_none() && !lists {
        return None;
    }
    let toast = egui::Id::unique("toast");
    Some(ctx.viewport(|v| {
        let pass = if last { &v.prev_pass } else { &v.this_pass };
        let mine = |layer: &egui::LayerId| if lists { layer.order == egui::Order::Foreground && layer.id != toast && Some(*layer) != modal } else { Some(*layer) == modal };
        pass.widgets
            .layers()
            .filter(|(layer, _)| mine(layer))
            .flat_map(|(_, widgets)| widgets.iter())
            // (What takes both is a text field or a scroll bar.)
            .filter(|w| w.enabled && w.sense.is_focusable() && w.sense.senses_click() && !w.sense.senses_drag() && w.rect.width() >= 4.0 && w.rect.height() >= 4.0)
            .map(|w| Stop { id: w.id, rect: w.rect })
            .collect()
    }))
}

fn press(raw: &mut egui::RawInput, key: egui::Key) {
    for pressed in [true, false] {
        raw.events.push(egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::NONE });
    }
}

/// The control a list or a question starts at: said by who draws it ([`App`]'s are `picker_open` and the main `button`).
pub fn starts_here(ui: &egui::Ui, id: egui::Id) {
    ui.data_mut(|d| d.get_temp_mut_or_default::<Vec<egui::Id>>(egui::Id::unique("pad_starts")).push(id));
}

impl App {
    /// The pads are read from here on.
    pub(super) fn start_pads(&self, ctx: &egui::Context) {
        let ctx = ctx.clone();
        self.pad.pads.listen(self.s.on("pad_mode"), false);
        if self.s.on("pad_mode") && self.s.on("pad_sound") {
            sound::prepare();
        }
        self.pad.pads.start(crate::single::pad_event(&self.root.dir), move || ctx.request_repaint());
    }

    /// A sound of the version for a pad: none while the game runs.
    pub(super) fn cue(&self, cue: Cue) {
        if self.s.on("pad_sound") && !self.game_was_running {
            sound::play(cue, sound::loudness(self.s.get("pad_volume")));
        }
    }

    /// What the pad did since the last frame, before the frame takes its input.
    pub(super) fn pad_input(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        let events = self.pad.pads.take();
        // The Advanced page's switch: off, a pad is nothing to the launcher.
        let on = self.s.on("pad_mode");
        self.pad.pads.listen(on, self.pad_version());
        let here = on && self.pad.pads.shown().is_some();
        if here != self.pad.here {
            (self.pad.here, self.pad.hint) = (here, here.then_some(f64::INFINITY));
        }
        if !on {
            (self.pad.on, self.pad.come) = (false, None);
            self.close_pad_version();
            return;
        }
        if self.pad.on {
            let pointer = ctx.pointer_latest_pos();
            let mouse = raw.events.iter().any(|e| match e {
                egui::Event::PointerMoved(p) => pointer.is_none_or(|was| was.distance(*p) > 1.5),
                egui::Event::PointerButton { .. } | egui::Event::MouseWheel { .. } => true,
                _ => false,
            });
            let keys = raw.events.iter().any(|e| matches!(e, egui::Event::Key { pressed: true, .. } | egui::Event::Text(_)));
            self.pad.on = !mouse && !keys && self.pad_version();
            if mouse && let Some(id) = self.pad.at {
                ctx.memory_mut(|m| m.surrender_focus(id));
            }
        }
        for e in events {
            match e {
                // (Windows' own dialogs, a folder's, are not the launcher's window.)
                Event::Press(Key::Home, model) if raw.focused => {
                    self.pad.model = model;
                    self.pad_switch(ctx);
                    self.pad.on = self.pad_version();
                }
                Event::Press(key, model) if raw.focused && self.pad_version() => self.pad_press(ctx, raw, key, model),
                Event::Come(model) => (self.pad.model, self.pad.come) = (model, Some(Instant::now())),
                Event::On(model) if self.pad_version() => {
                    (self.pad.model, self.pad.low_told) = (model, false);
                    self.note(fmt(self.t("pad_on"), &[model.name()]), Vec::new());
                }
                Event::Off if self.pad_version() => self.note(self.t("pad_off"), Vec::new()),
                _ => {}
            }
        }
        // Its window is in front now: its version, unless it is there already. (Told of the front a frame or two later.)
        if let Some(since) = self.pad.come {
            // (By the clock: the last frame's time can be long gone. And not before the opening card is.)
            let late = since.elapsed() > Duration::from_secs(if raw.focused { 12 } else { 3 });
            if raw.focused && !self.pad_early(ctx) || late {
                self.pad.come = None;
                if !late && !self.pad_version() {
                    self.pad_switch(ctx);
                }
                self.pad.on = self.pad_version();
            } else {
                ctx.request_repaint();
            }
        }
        if self.pad_version() {
            self.pad_low();
        }
    }

    /// A low battery is said once.
    fn pad_low(&mut self) {
        match self.pad.pads.shown().and_then(|s| s.battery) {
            Some(b) if b.low() && !self.pad.low_told && self.toast.is_none() => {
                self.pad.low_told = true;
                let charge = if let Charge::Percent(p) = b.charge { format!("  ·  {p}%") } else { String::new() };
                self.note(format!("{}{charge}", self.t("pad_low")), Vec::new());
            }
            Some(Battery { charging: true, .. }) => self.pad.low_told = false,
            _ => {}
        }
    }

    /// A press in the version for a pad: its own, or an answer to the question over it.
    fn pad_press(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput, key: Key, model: Model) {
        (self.pad.on, self.pad.model) = (true, model);
        let Some(stops) = stops(ctx, true) else {
            self.mode_press(key);
            return;
        };
        let at = stops.iter().find(|s| Some(s.id) == self.pad.at);
        match key {
            Key::Back => {
                press(raw, egui::Key::Escape);
                self.cue(Cue::Back);
            }
            Key::Accept => {
                let Some(at) = at else { return };
                // As the keyboard does: Enter on what has the focus.
                ctx.memory_mut(|m| m.request_focus(at.id));
                press(raw, egui::Key::Enter);
                self.pad.close_lists = egui::Popup::is_any_open(ctx);
                self.cue(Cue::Accept);
            }
            Key::Up | Key::Down | Key::Left | Key::Right => {
                let to = at.and_then(|at| next(at.rect, key, &stops));
                self.pad.at = to.map(|s| s.id).or(self.pad.at);
                self.cue(if to.is_some() { Cue::Move(matches!(key, Key::Down | Key::Right)) } else { Cue::Edge });
            }
            _ => {}
        }
    }

    /// The frame is drawn: what is picked of a question's controls is settled, given the focus, and ringed.
    pub(super) fn pad_after(&mut self, ctx: &egui::Context) {
        if std::mem::take(&mut self.pad.close_lists) {
            egui::Popup::close_all(ctx);
            ctx.request_repaint();
        }
        let starts = ctx.data_mut(|d| std::mem::take(d.get_temp_mut_or_default::<Vec<egui::Id>>(egui::Id::unique("pad_starts"))));
        if !self.pad.on {
            return;
        }
        let stops = stops(ctx, false);
        if stops.is_some() != self.pad.over {
            (self.pad.over, self.pad.at) = (stops.is_some(), None);
        }
        let Some(stops) = stops else { return };
        let mut at = stops.iter().find(|s| Some(s.id) == self.pad.at);
        if at.is_none() {
            let reads = |a: &&Stop, b: &&Stop| (a.rect.top(), a.rect.left()).partial_cmp(&(b.rect.top(), b.rect.left())).unwrap_or(std::cmp::Ordering::Equal);
            at = stops.iter().find(|s| starts.contains(&s.id)).or_else(|| stops.iter().min_by(reads));
            ctx.request_repaint();
        }
        self.pad.at = at.map(|s| s.id);
        let Some(at) = at else { return };
        if ctx.memory(|m| m.focused()) != Some(at.id) {
            ctx.memory_mut(|m| m.request_focus(at.id));
            ctx.request_repaint();
        }
        let clip = ctx.viewport(|v| v.this_pass.widgets.get(at.id).map_or(at.rect, |w| w.interact_rect)).expand(5.0);
        let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("pad_ring"))).with_clip_rect(clip);
        p.rect_stroke(at.rect.expand(2.0), CornerRadius::same(10), Stroke::new(2.0, c::WHITE), StrokeKind::Outside);
    }
}

#[cfg(test)]
mod tests {
    use super::super::pad_mode::Stage;
    use super::*;

    fn stop(name: &str, x: f32, y: f32, w: f32) -> Stop {
        Stop { id: egui::Id::unique(name), rect: Rect::from_min_size(pos2(x, y), vec2(w, 32.0)) }
    }

    #[test]
    fn the_ways_lead_from_control_to_control() {
        let all = [stop("list", 640.0, 100.0, 200.0), stop("back", 850.0, 103.0, 26.0), stop("switch", 834.0, 160.0, 42.0), stop("low", 600.0, 220.0, 90.0), stop("mid", 692.0, 220.0, 90.0), stop("high", 784.0, 220.0, 90.0)];
        let find = |name: &str| *all.iter().find(|s| s.id == egui::Id::unique(name)).unwrap();
        for (from, key, to) in [
            ("list", Key::Right, Some("back")),
            ("back", Key::Left, Some("list")),
            // No row is passed over, whatever it has.
            ("list", Key::Down, Some("switch")),
            ("switch", Key::Down, Some("high")),
            ("high", Key::Left, Some("mid")),
            ("low", Key::Up, Some("switch")),
            ("switch", Key::Up, Some("back")),
            ("list", Key::Up, None),
            ("mid", Key::Down, None),
        ] {
            assert_eq!(next(find(from).rect, key, &all).map(|s| s.id), to.map(egui::Id::unique), "{from} {key:?}");
        }
    }

    /// The whole window, run without one.
    struct Bench {
        app: App,
        ctx: egui::Context,
        time: f64,
        last: Option<egui::FullOutput>,
        /// In pixels: the window's now, as a window, and the whole screen's.
        size: egui::Vec2,
        window: egui::Vec2,
        screen: egui::Vec2,
        /// The size asked for, and in how many passes it is there.
        asked: Option<(usize, egui::Vec2)>,
        /// The pictures (the letters', the symbol's): the width and the points of each.
        pictures: std::collections::HashMap<egui::TextureId, (usize, Vec<Color32>)>,
        dir: PathBuf,
        /// Another window is in front.
        away: bool,
    }

    impl Bench {
        fn new(name: &str, size: egui::Vec2) -> Bench {
            let dir = std::env::temp_dir().join(format!("aurix-pad-{name}-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            let ctx = egui::Context::default();
            fonts(&ctx, &[]);
            style(&ctx);
            let mut app = App::new(crate::paths::Root::at(&dir), Some("pt".into()), Some(0));
            // Past the opening card and the first frames (they look for windows and for a newer version).
            (app.splash_done, app.frames, app.reco_pending_first) = (true, 10, false);
            let mut b = Bench { app, ctx, time: 0.0, last: None, size, window: size, screen: vec2(1920.0, 1080.0), asked: None, pictures: Default::default(), dir, away: false };
            b.run(4);
            b
        }

        fn pass(&mut self, events: Vec<egui::Event>) {
            self.time += 1.0 / 60.0;
            if let Some((left, size)) = &mut self.asked {
                if *left == 0 {
                    self.size = *size;
                    self.asked = None;
                } else {
                    *left -= 1;
                }
            }
            let room = Rect::from_min_size(pos2(0.0, 0.0), self.size / self.ctx.zoom_factor());
            let mut raw = egui::RawInput { screen_rect: Some(room), time: Some(self.time), focused: !self.away, events, ..Default::default() };
            self.app.pad_input(&self.ctx, &mut raw);
            let app = &mut self.app;
            let mut out = self.ctx.run_ui(raw, |ui| app.draw(ui));
            for command in out.viewport_output.values().flat_map(|v| &v.commands) {
                if let egui::ViewportCommand::Fullscreen(on) = command {
                    self.asked = Some((3, if *on { self.screen } else { self.window }));
                }
            }
            for (id, all) in &out.textures_delta.set {
                for d in all {
                    let egui::ImageData::Color(image) = &d.image;
                    let ([w, _], points) = (image.resolution(), image.pixels());
                    match d.pos {
                        None => drop(self.pictures.insert(*id, (w, points.to_vec()))),
                        Some([x, y]) => {
                            let (wide, all) = self.pictures.get_mut(id).unwrap();
                            for (n, line) in points.chunks(w).enumerate() {
                                let to = (y + n) * *wide + x;
                                all[to..to + w].copy_from_slice(line);
                            }
                        }
                    }
                }
            }
            // (Taken above: what is left untaken is an error of this library's.)
            out.textures_delta.clear();
            self.last = Some(out);
        }

        fn run(&mut self, passes: usize) {
            for _ in 0..passes {
                self.pass(Vec::new());
            }
        }

        fn press(&mut self, key: Key) {
            self.app.pad.pads.put(Event::Press(key, Model::DualShock4), self.app.pad.pads.shown());
            self.run(3);
        }

        fn at(&self) -> Option<Stop> {
            stops(&self.ctx, true)?.into_iter().find(|s| Some(s.id) == self.app.pad.at)
        }

        fn stage(&self) -> Stage {
            self.app.mode.stage
        }

        fn toast(&mut self) -> Option<String> {
            self.app.toast.take().map(|t| t.text)
        }

        fn click(&mut self, at: egui::Pos2) {
            self.pass(vec![egui::Event::PointerMoved(at)]);
            for pressed in [true, false] {
                self.pass(vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE }]);
            }
            self.run(2);
        }

        /// The middle of what is drawn with that name.
        fn middle(&self, id: egui::Id) -> egui::Pos2 {
            self.ctx.read_response(id).unwrap().rect.center()
        }

        /// The last pass's points on the screen: its triangles filled here.
        fn painted(&self) -> Vec<[f32; 3]> {
            let out = self.last.as_ref().unwrap();
            let (w, h) = (self.size.x as usize, self.size.y as usize);
            let zoom = self.ctx.pixels_per_point();
            let mut px = vec![[10.0f32, 10.0, 12.0]; w * h];
            for shape in self.ctx.tessellate(out.shapes.clone(), zoom) {
                let egui::epaint::Primitive::Mesh(m) = &shape.primitive else { continue };
                let (wide, ref points) = self.pictures[&m.texture_id];
                let clip = shape.clip_rect * zoom;
                for t in m.indices.chunks_exact(3) {
                    let v = [0, 1, 2].map(|i| m.vertices[t[i] as usize]).map(|v| egui::epaint::Vertex { pos: (v.pos.to_vec2() * zoom).to_pos2(), ..v });
                    let cross = |a: egui::Pos2, b: egui::Pos2, c: egui::Pos2| (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
                    let area = cross(v[0].pos, v[1].pos, v[2].pos);
                    if area == 0.0 {
                        continue;
                    }
                    let bound = Rect::from_points(&v.map(|v| v.pos)).intersect(clip);
                    for y in bound.top().max(0.0).floor() as usize..(bound.bottom().max(0.0).ceil() as usize).min(h) {
                        for x in bound.left().max(0.0).floor() as usize..(bound.right().max(0.0).ceil() as usize).min(w) {
                            let q = pos2(x as f32 + 0.5, y as f32 + 0.5);
                            let k = [cross(v[1].pos, v[2].pos, q) / area, cross(v[2].pos, v[0].pos, q) / area, cross(v[0].pos, v[1].pos, q) / area];
                            if k.iter().any(|k| *k < 0.0) || !clip.contains(q) {
                                continue;
                            }
                            let uv = (0..3).fold(egui::Vec2::ZERO, |s, i| s + v[i].uv.to_vec2() * k[i]);
                            let at = |f: f32, n: usize| ((f * n as f32) as usize).min(n - 1);
                            let ink = points[at(uv.y, points.len() / wide) * wide + at(uv.x, wide)].to_array();
                            let c: Vec<f32> = (0..4).map(|n| (0..3).map(|i| f32::from(v[i].color.to_array()[n]) * k[i]).sum::<f32>() * f32::from(ink[n]) / 255.0).collect();
                            let p = &mut px[y * w + x];
                            for n in 0..3 {
                                p[n] = c[n] + p[n] * (1.0 - c[3] / 255.0);
                            }
                        }
                    }
                }
            }
            px
        }

        /// The picture of the last pass, to look at: into `AURIX_PANEL_SHOT` if there is one.
        fn picture(&self, name: &str) {
            let Some(dir) = std::env::var_os("AURIX_PANEL_SHOT") else { return };
            let px = self.painted();
            let mut file = format!("P6\n{} {}\n255\n", self.size.x, self.size.y).into_bytes();
            file.extend(px.iter().flatten().map(|v| v.clamp(0.0, 255.0) as u8));
            std::fs::write(std::path::Path::new(&dir).join(format!("launcher-{name}.ppm")), file).unwrap();
        }
    }

    impl Drop for Bench {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    const FULL: egui::Vec2 = vec2(1080.0, 740.0);
    const SMALL: egui::Vec2 = vec2(820.0, 520.0);

    fn a_pad(model: Model, percent: u8, charging: bool) -> Option<Shown> {
        Some(Shown { model, battery: Some(Battery { charge: Charge::Percent(percent), charging }), cable: Some(charging), ..Default::default() })
    }

    /// A bench whose launcher knows its PC, and a pad that is there; in the window (`full`: on the whole screen).
    fn with_pad(name: &str, size: egui::Vec2, lang: Lang, full: bool) -> Bench {
        let mut b = Bench::new(name, size);
        (b.app.hw_rx, b.app.lang, b.app.game_was_running) = (None, lang, false);
        b.app.s.set("pad_full", if full { "on" } else { "off" });
        // (Nothing of this PC's: the same everywhere.)
        b.app.game_checked = Some(Instant::now() + Duration::from_secs(3600));
        b.app.hw = Some(Hardware { gpu: "AMD Radeon RX 5700 XT".into(), vram_gb: 8.0, ram_gb: 32.0, screen_w: 1920, screen_h: 1080, hz: 75, threads: 16 });
        // The game's program with FSR, and no game's folder: PLAY asks for it, and starts nothing.
        let bin = b.dir.join("bin");
        std::fs::create_dir_all(bin.join("fsr")).unwrap();
        std::fs::write(bin.join("fsr").join("amd_fidelityfx_loader_dx12.dll"), b"x").unwrap();
        b.app.root.layer = Some(crate::paths::Layer { exe: bin.join("aurix.exe"), bin, replace: None, home: b.dir.clone() });
        b.app.pad.pads.put(Event::On(Model::DualShock4), a_pad(Model::DualShock4, 85, false));
        b.run(2);
        b
    }

    /// Its version opened, past the presentation.
    fn opened(name: &str, size: egui::Vec2, lang: Lang, full: bool) -> Bench {
        let mut b = with_pad(name, size, lang, full);
        fonts(&b.ctx, &Some(lang).filter(|l| l.asian()).into_iter().collect::<Vec<_>>());
        b.app.letters = Some(lang).filter(|l| l.asian()).into_iter().collect();
        b.press(Key::Home);
        b.run(40);
        b.press(Key::Accept);
        assert_eq!(b.stage(), Stage::Here);
        b.run(20);
        b
    }

    /// "Support AURIX" and the community's link are in the usual version's rail whatever the window's size, whole and over
    /// nothing else; at the size it opens with, as the two large cards.
    fn the_links_are_there(lang: Lang) {
        let mut b = with_pad(&format!("links-{}", lang.code()), FULL, lang, false);
        for h in (520..=1080).step_by(20) {
            b.size = vec2(if h < 740 { 820.0 } else { 1080.0 }, h as f32);
            b.run(3);
            let [support, community] = ["rail_support", "rail_community"].map(|n| b.ctx.read_response(egui::Id::unique(n)).unwrap_or_else(|| panic!("no {n} at {h}")).rect);
            assert!(!support.intersects(community) && support.height() >= 34.0 && community.bottom() < h as f32 - 72.0, "{h}: {support:?} {community:?}");
            assert_eq!(support.height() == 52.0, support.bottom() < community.top(), "{h}");
            assert!(h < 740 || support.height() == 52.0, "{h}");
            if [520, 740].contains(&h) {
                b.run(20);
                b.picture(&format!("links-{}-{h}", lang.code()));
            }
        }
    }

    #[test]
    fn the_support_and_the_community_are_always_in_the_rail_pt() {
        the_links_are_there(Lang::Pt);
    }

    #[test]
    fn the_support_and_the_community_are_always_in_the_rail_de() {
        the_links_are_there(Lang::De);
    }

    #[test]
    fn the_support_and_the_community_are_always_in_the_rail_ru() {
        the_links_are_there(Lang::Ru);
    }

    /// The two cards' lines are whole in every language.
    #[test]
    fn the_links_lines_are_never_cut() {
        let b = with_pad("lines", FULL, Lang::Pt, false);
        for lang in Lang::ALL {
            fonts(&b.ctx, &Some(lang).filter(|l| l.asian()).into_iter().collect::<Vec<_>>());
            let mut out = b.ctx.run_ui(Default::default(), |ui| {
                for (key, f, room) in [
                    ("support_card", crate::ui::strong(), 147.0),
                    ("support_card_sub", crate::ui::small(), 147.0),
                    ("discord_sub", crate::ui::small(), 131.0),
                    ("b_support", crate::ui::font(12.5, "semibold"), 79.0),
                ] {
                    let w = crate::ui::widgets::text_w(ui, crate::texts::text(lang, key), f);
                    assert!(w <= room, "{} {key}: {w} of {room}", lang.code());
                }
            });
            out.textures_delta.clear();
        }
    }

    /// The usual version: a pad is nothing to it, but for its middle button.
    #[test]
    fn the_usual_version_takes_nothing_from_a_pad() {
        let mut b = with_pad("usual", FULL, Lang::Pt, false);
        b.run(20);
        let (page, before) = (b.app.page, b.app.s.clone());
        for key in [Key::Down, Key::Accept, Key::Next, Key::Right, Key::Start, Key::Back, Key::Full] {
            b.press(key);
        }
        b.app.pad.pads.put(Event::Off, None);
        b.run(2);
        b.app.pad.pads.put(Event::On(Model::DualSense), a_pad(Model::DualSense, 9, false));
        b.run(2);
        assert!(!b.app.pad.on && !b.app.pad_version() && b.app.page == page && b.app.s == before && b.app.toast.is_none());
        assert_eq!(sound::tests::heard(), []);
        b.picture("usual");
        // The symbol beside the name: a point of its left side.
        assert_eq!(b.painted()[39 * b.size.x as usize + 33], [255.0; 3]);
        // Its middle button pressed twice: the version for it, and by the same the usual one again.
        b.press(Key::Home);
        assert!(b.app.pad_version() && b.app.pad.on);
        b.run(260);
        assert_eq!(b.stage(), Stage::Here);
        b.press(Key::Home);
        assert!(!b.app.pad_version() && !b.app.pad.on);
        // The switch: nothing at all.
        b.app.s.set("pad_mode", "off");
        b.press(Key::Home);
        assert!(!b.app.pad_version());
        // The Advanced page's rows for it: the switch alone while it is off.
        for on in ["off", "on"] {
            let mut b = Bench::new("advanced", vec2(1080.0, 1200.0));
            b.app.s.set("pad_mode", on);
            b.app.go(P_ADVANCED);
            b.run(30);
            b.picture(&format!("advanced-{on}"));
        }
        // Not over a question.
        let mut b = with_pad("waits", FULL, Lang::Pt, false);
        b.app.ask("Uma pergunta?", Kind::Question, Then::Nothing);
        b.run(3);
        b.press(Key::Home);
        assert!(!b.app.pad_version());
    }

    #[test]
    fn the_opening_card_shows_the_symbol() {
        let mut b = Bench::new("card", vec2(300.0, 260.0));
        (b.app.splash_done, b.app.opened_at) = (false, None);
        b.run(45);
        assert!(!b.app.splash_done);
        b.picture("card");
        // It is over the name, in the middle; under its top there is only its white.
        let px = b.painted();
        assert!((76..101).any(|y| px[y * 300 + 144] == [255.0; 3]), "no symbol");
    }

    #[test]
    fn what_is_told_of_the_pad_is_told_in_its_version() {
        let mut b = opened("told", FULL, Lang::Pt, false);
        for (model, name) in [(Model::DualSense, "DualSense"), (Model::XboxSeries, "Xbox Series")] {
            b.app.pad.pads.put(Event::Off, None);
            b.run(2);
            assert_eq!(b.toast().as_deref(), Some("Controle desconectado"));
            assert_eq!(b.stage(), Stage::Here, "it stays");
            b.app.pad.pads.put(Event::On(model), a_pad(model, 60, false));
            b.run(40);
            b.picture(&format!("told-{name}"));
            let told = b.toast().unwrap();
            assert!(told.contains(model.name()), "{told}");
        }
        // Low, told once; the cable in, no more.
        b.app.pad.pads.show(a_pad(Model::DualShock4, 15, false));
        b.run(2);
        assert_eq!(b.toast().as_deref(), Some("Bateria do controle fraca  ·  15%"));
        b.run(5);
        assert!(b.app.toast.is_none());
        b.picture("told-low");
        b.app.pad.pads.show(a_pad(Model::DualShock4, 15, true));
        b.run(2);
        assert!(b.app.toast.is_none());
        b.picture("told-charging");
        // The mouse has it, and a press takes it back.
        b.pass(vec![egui::Event::PointerMoved(pos2(500.0, 300.0))]);
        assert!(!b.app.pad.on);
        b.press(Key::Down);
        assert!(b.app.pad.on);
    }

    #[test]
    fn the_presentation_comes_whole_once_and_a_press_ends_it() {
        for full in [false, true] {
            let mut b = with_pad(if full { "comes-full" } else { "comes" }, FULL, Lang::Pt, full);
            sound::tests::heard();
            b.app.pad.pads.put(Event::Press(Key::Home, Model::DualShock4), b.app.pad.pads.shown());
            b.run(1);
            // (The dark, until the window has the whole screen.)
            let mut wait = 0;
            while b.stage() == (Stage::Coming { since: f64::INFINITY, whole: true }) {
                assert!(full && wait < 30, "{wait}");
                wait += 1;
                b.run(1);
            }
            assert_eq!(b.size, if full { b.screen } else { FULL });
            assert_eq!(b.ctx.zoom_factor(), if full { 1.45 } else { 1.0 });
            // The whole of it, at its moments (60 frames a second).
            let mut at = 0;
            for (frame, name) in [(8, "a-card-in"), (45, "b-card"), (76, "c-fly"), (112, "d-fly"), (138, "f-lock"), (149, "g-whole"), (160, "h-burst"), (180, "i-stands"), (203, "j-goes"), (228, "k-goes"), (240, "l-goes")] {
                b.run(frame - at);
                at = frame;
                assert!(matches!(b.stage(), Stage::Coming { .. }), "{name}");
                if full || frame < 50 {
                    b.picture(&format!("mode-{}{name}", if full { "" } else { "window-" }));
                }
            }
            b.run(20);
            assert_eq!((b.stage(), sound::tests::heard()), (Stage::Here, vec![Some(Cue::Whole)]));
            // Out, and in again: the card alone, and a press ends it.
            b.press(Key::Home);
            assert!(!b.app.pad_version());
            b.run(40);
            assert_eq!((b.size, b.ctx.zoom_factor()), (FULL, 1.0));
            b.press(Key::Home);
            b.run(50);
            assert!(matches!(b.stage(), Stage::Coming { whole: false, .. }));
            b.press(Key::Accept);
            assert_eq!(b.stage(), Stage::Here);
            assert_eq!(sound::tests::heard(), [Some(Cue::Leave), Some(Cue::Found), None]);
        }
    }

    /// The note in the Play page's top: there while it stays, in each language and size, and not with the game open.
    #[test]
    fn the_note_of_the_two_presses_passes_by_in_the_play_page() {
        for (size, of) in [(FULL, "full"), (SMALL, "small")] {
            for lang in Lang::ALL {
                let mut b = with_pad("hint", size, lang, true);
                fonts(&b.ctx, &Some(lang).filter(|l| l.asian()).into_iter().collect::<Vec<_>>());
                b.app.letters = Some(lang).filter(|l| l.asian()).into_iter().collect();
                b.app.s.set("perf_last", "");
                b.run(170);
                b.picture(&format!("hint-{of}-{lang:?}").to_lowercase());
            }
        }
        // Once for the pad: it does not come back until another pad does, nor once the way in was used.
        let mut b = with_pad("hint-once", FULL, Lang::Pt, false);
        let there = |b: &Bench| b.app.pad.hint.is_some();
        assert!(there(&b));
        b.run(8 * 60);
        assert!(!there(&b), "it went by");
        b.run(60 * 60);
        assert!(!there(&b), "and stays away");
        b.app.pad.pads.show(None);
        b.run(3);
        assert!(!there(&b), "nothing without a pad");
        b.app.pad.pads.show(a_pad(Model::DualSense, 40, false));
        b.run(3);
        assert!(there(&b), "another one is connected");
        b.press(Key::Home);
        assert!(b.app.pad_version() && !there(&b), "the way in is known");
    }

    /// Its middle button twice with another window in front: the window came forward for it, and its version is there, once
    /// the window is told that it is in front; it is never left that way.
    #[test]
    fn it_comes_forward_for_the_pad_and_opens_its_version() {
        let mut b = with_pad("come", FULL, Lang::Pt, false);
        b.away = true;
        b.app.pad.pads.put(Event::Come(Model::DualShock4), a_pad(Model::DualShock4, 85, false));
        b.run(5);
        assert!(!b.app.pad_version(), "not in front yet");
        // (The window drew nothing for a long time before.)
        b.time += 60.0;
        b.away = false;
        b.run(2);
        assert!(b.app.pad_version());
        b.app.pad.pads.put(Event::Come(Model::DualShock4), a_pad(Model::DualShock4, 85, false));
        b.run(5);
        assert!(b.app.pad_version(), "there already: it stays");
        b.press(Key::Accept);
        b.run(5);
        b.press(Key::Home);
        assert!(!b.app.pad_version());
        // Too late: the front was not given to it.
        b.away = true;
        b.app.pad.pads.put(Event::Come(Model::DualShock4), a_pad(Model::DualShock4, 85, false));
        b.run(2);
        b.app.pad.come = Instant::now().checked_sub(Duration::from_secs(4));
        b.run(2);
        b.away = false;
        b.run(5);
        assert!(!b.app.pad_version());
    }

    /// The pictures the project's page shows, all there and in English (made only where pictures are asked for).
    #[test]
    fn the_pictures_of_the_projects_page() {
        if std::env::var_os("AURIX_PANEL_SHOT").is_none() {
            return;
        }
        let game = std::path::PathBuf::from(std::env::var_os("PUBLIC").unwrap()).join("My game");
        std::fs::create_dir_all(&game).unwrap();
        std::fs::File::create(game.join(crate::paths::GAME_EXE)).unwrap().set_len(2 << 20).unwrap();
        let ready = |b: &mut Bench| {
            for (part, file) in [("D3D12", "D3D12Core.dll"), ("xess", "libxess.dll"), ("xess", "libxess_fg.dll"), ("xess", "libxell.dll")] {
                let dir = b.dir.join("bin").join(part);
                std::fs::create_dir_all(&dir).unwrap();
                std::fs::write(dir.join(file), b"x").unwrap();
            }
            b.app.s.set("game_dir", game.display().to_string());
        };
        let mut b = with_pad("page", FULL, Lang::En, true);
        ready(&mut b);
        b.run(200);
        b.picture("page-play");
        b.app.go(PAGES.iter().position(|p| p.0 == "upscaling").unwrap());
        b.run(60);
        b.picture("page-upscaling");
        let mut b = opened("page-pad", FULL, Lang::En, true);
        ready(&mut b);
        b.run(60);
        b.picture("page-controller");
        b.press(Key::Next);
        b.run(60);
        b.picture("page-controller-display");
        let _ = std::fs::remove_dir_all(&game);
    }

    /// A choice changed with the game open: the game's file has it, and the answer is told.
    #[test]
    fn a_choice_changed_with_the_game_open_goes_to_the_game() {
        let mut b = with_pad("togame", FULL, Lang::Pt, true);
        let (s, layer) = crate::play::for_tests("togame-game");
        b.app.s.set("game_dir", s.get("game_dir").to_owned());
        b.app.s.set("window_mode", "windowed");
        b.app.root.layer = Some(layer.clone());
        b.run(2);
        let data = layer.home.join("data").join("7952987A");
        std::fs::create_dir_all(&data).unwrap();
        b.app.game_was_running = true;
        b.app.s.set("window_mode", "fullscreen");
        b.run(2);
        std::thread::sleep(crate::live::STILL);
        b.run(2);
        assert!(std::fs::read_to_string(data.join("aurix-live.ini")).unwrap().contains("borderless = on"));
        assert!(b.toast().is_none());
        std::fs::remove_file(data.join("aurix-live.ini")).unwrap();
        std::fs::write(data.join("aurix-live-done.ini"), "applied = 1\r\nskipped = 0\r\nrestart = 0\r\n").unwrap();
        b.run(2);
        assert_eq!(b.toast().as_deref(), Some("Aplicado no jogo"));
        // The first tab's "full screen" is the game's while it is open, and the panel stays as it is.
        b.press(Key::Home);
        b.run(20);
        for key in [Key::Down, Key::Right, Key::Right, Key::Accept] {
            b.press(key);
        }
        assert_eq!((b.app.s.get("window_mode"), b.app.s.on("pad_full"), b.size), ("windowed", true, FULL));
        b.press(Key::Accept);
        assert_eq!(b.app.s.get("window_mode"), "fullscreen");
        b.picture("mode-running-window");
        let _ = std::fs::remove_dir_all(&layer.home);
    }

    #[test]
    fn with_the_game_open_it_comes_without_a_sound_or_a_picture() {
        let mut b = with_pad("quiet", FULL, Lang::Pt, true);
        b.app.game_was_running = true;
        sound::tests::heard();
        b.press(Key::Home);
        assert_eq!((b.stage(), b.size), (Stage::Here, FULL));
        b.run(20);
        b.picture("mode-running");
        for key in [Key::Next, Key::Down, Key::Right, Key::Home] {
            b.press(key);
        }
        assert!(!b.app.pad_version());
        assert_eq!(sound::tests::heard(), []);
        // Switched off while it is there: it goes, and the window is as it was.
        let mut b = opened("off", FULL, Lang::Pt, true);
        assert_eq!(b.size, b.screen);
        b.app.s.set("pad_mode", "off");
        b.run(40);
        assert!(!b.app.pad_version() && b.size == FULL && b.ctx.zoom_factor() == 1.0);
    }

    #[test]
    fn over_the_game_the_panel_never_takes_the_whole_screen() {
        let mut b = opened("over-full", FULL, Lang::Pt, true);
        assert_eq!(b.size, b.screen);
        // The game opens: the panel is back in its window, and nothing there asks for more.
        b.app.game_was_running = true;
        b.app.game_checked = Some(std::time::Instant::now());
        b.run(40);
        assert_eq!(b.size, FULL);
        b.press(Key::Full);
        b.run(40);
        assert_eq!((b.size, b.app.s.on("pad_full")), (FULL, true));
        for _ in 0..4 {
            b.press(Key::Next);
        }
        for _ in 0..b.app.mode_rows_count() {
            let before = b.app.s.clone();
            b.press(Key::Right);
            b.press(Key::Left);
            assert!(!before.differences(&b.app.s).contains(&"pad_full"));
            b.press(Key::Down);
        }
        assert_eq!((b.size, b.app.s.on("pad_full")), (FULL, true));
        // The game closed: as it was chosen.
        b.app.game_was_running = false;
        b.run(40);
        assert_eq!(b.size, b.screen);
    }

    #[test]
    fn the_buttons_beside_play_start_and_start_again() {
        let mut b = opened("ways", FULL, Lang::Pt, false);
        // Each way to start goes through PLAY's own checks (here: no game's folder).
        for downs in 0..3 {
            b.press(Key::Right);
            b.press(Key::Accept);
            for _ in 0..downs {
                b.press(Key::Down);
            }
            b.press(Key::Accept);
            assert_eq!((b.app.dialogs.len(), b.app.prep.is_none()), (1, true), "{downs}");
            b.press(Key::Back);
            b.press(Key::Left);
        }
        // While it runs: to start again. With no game to close there is nothing to open again.
        b.app.game_was_running = true;
        b.app.game_checked = Some(std::time::Instant::now());
        b.press(Key::Right);
        assert_eq!(b.app.mode_place(), (0, 1));
        b.run(10);
        b.picture("mode-restart");
        // Asked while one is closing: once closed, PLAY.
        let (tx, rx) = std::sync::mpsc::channel();
        (b.app.stopping, b.app.again) = (Some(rx), true);
        b.run(4);
        b.picture("mode-closing");
        assert!(b.app.dialogs.is_empty() && b.app.again);
        tx.send(Vec::new()).unwrap();
        b.run(4);
        assert_eq!((b.app.dialogs.len(), b.app.again), (1, false));
        // One that does not close is not opened over.
        b.press(Key::Back);
        let (tx, rx) = std::sync::mpsc::channel();
        (b.app.stopping, b.app.again) = (Some(rx), true);
        tx.send(vec![1]).unwrap();
        b.run(4);
        assert!(!b.app.again);
    }

    /// While the shaders are made ready the two buttons stay as they are, and the bar is under them.
    #[test]
    fn the_shaders_have_a_bar_under_the_buttons() {
        use std::os::windows::process::CommandExt;
        const NO_WINDOW: u32 = 0x0800_0000;
        for (name, size, lang) in [("pt", FULL, Lang::Pt), ("ru", FULL, Lang::Ru), ("pt-small", SMALL, Lang::Pt), ("de-small", SMALL, Lang::De)] {
            let mut b = opened(&format!("prep-{name}"), size, lang, false);
            let (_, layer) = crate::play::for_tests(&format!("prep-{name}-game"));
            b.app.root.layer = Some(layer.clone());
            let file = layer.home.join("prepare-test.txt");
            for (then_play, line, picture) in [(false, "making 3120 5000 60000", "making"), (true, "making 4970 5000 90000", "almost")] {
                std::fs::write(&file, line).unwrap();
                let child = std::process::Command::new("ping").args(["-n", "20", "127.0.0.1"]).creation_flags(NO_WINDOW).stdout(std::process::Stdio::null()).spawn().unwrap();
                b.app.prep = Some(crate::prepare::Run::new(file.clone(), child, then_play));
                b.app.prep.as_mut().unwrap().look();
                b.press(if then_play { Key::Right } else { Key::Left });
                b.run(40);
                let lines = b.app.mode_words(0);
                assert_eq!(lines[0], crate::texts::text(lang, "play"));
                assert_eq!(lines[1], crate::texts::text(lang, "prep_cancel"));
                b.picture(&format!("mode-prep-{picture}-{name}"));
                b.app.prep.as_mut().unwrap().end_for_tests();
            }
            b.app.prep = None;
            let _ = std::fs::remove_dir_all(&layer.home);
        }
    }

    #[test]
    fn each_press_has_its_sound_and_the_switch_ends_them() {
        let mut b = opened("sounds", FULL, Lang::Pt, false);
        sound::tests::heard();
        let heard = |b: &mut Bench, key| {
            b.press(key);
            sound::tests::heard()
        };
        for (key, cue) in [
            (Key::Up, Cue::Edge),
            (Key::Down, Cue::Move(true)),
            (Key::Right, Cue::Move(true)),
            (Key::Left, Cue::Move(false)),
            (Key::Accept, Cue::Accept),
            (Key::Down, Cue::Move(true)),
            (Key::Back, Cue::Back),
            (Key::Up, Cue::Move(false)),
            (Key::Next, Cue::Tab(true)),
            (Key::Right, Cue::Change(true)),
            (Key::Prev, Cue::Tab(false)),
        ] {
            assert_eq!(heard(&mut b, key), [Some(cue)], "{key:?}");
        }
        b.app.s.set("pad_sound", "off");
        assert_eq!(heard(&mut b, Key::Down), []);
    }

    /// Every row of every tab is walked, each choice taken and put back.
    fn each_setting_is_changed(langs: &[Lang], size: egui::Vec2, full: bool) {
        for &lang in langs {
            let name = format!("{}{}", lang.code(), if full { "-full" } else if size == SMALL { "-small" } else { "" });
            let mut b = opened(&format!("rows-{name}"), size, lang, full);
            let mut changed = HashSet::new();
            // The first tab: PLAY over its tiles, side by side.
            b.picture(&format!("mode-tab0-{name}"));
            let tiles = b.app.mode_rows_count() - 1;
            // Beside PLAY, the other ways to start: open, and left.
            b.press(Key::Right);
            assert_eq!(b.app.mode_place(), (0, 1));
            b.press(Key::Accept);
            b.run(10);
            b.picture(&format!("mode-ways-{name}"));
            assert_eq!(b.app.mode_choices(), Some(3));
            b.press(Key::Back);
            b.press(Key::Left);
            assert_eq!(b.app.mode_place(), (0, 0));
            b.press(Key::Down);
            for n in 2..=tiles {
                assert_eq!(b.app.mode_place(), (0, n));
                b.press(Key::Right);
            }
            b.press(Key::Up);
            assert_eq!(b.app.mode_place(), (0, 0));
            b.press(Key::Down);
            assert_eq!(b.app.mode_place(), (0, tiles), "where it was");
            for _ in 2..tiles {
                b.press(Key::Left);
            }
            b.run(12);
            b.press(Key::Accept);
            b.run(10);
            b.picture(&format!("mode-sheet-{name}"));
            b.press(Key::Down);
            let before = b.app.s.clone();
            b.press(Key::Accept);
            changed.extend(b.app.s.differences(&before));
            assert!(!changed.is_empty(), "a quick choice changes many");
            b.app.s = before;
            b.toast();
            for tab in 1..5 {
                b.press(Key::Next);
                b.run(16);
                let rows = b.app.mode_rows_count();
                for row in 0..rows {
                    assert_eq!(b.app.mode_place(), (tab, row));
                    if row == 1 {
                        b.run(14);
                        b.picture(&format!("mode-tab{tab}-{name}"));
                    }
                    let before = b.app.s.clone();
                    for key in [Key::Right, Key::Left] {
                        b.press(key);
                        changed.extend(b.app.s.differences(&before));
                    }
                    // Its list, where it has more than two: open, one further, taken.
                    b.app.s = before.clone();
                    if b.app.mode_choices().is_some_and(|n| n > 2) {
                        b.press(Key::Accept);
                        b.press(Key::Down);
                        if row == 1 && tab == 1 {
                            b.run(10);
                            b.picture(&format!("mode-list-{name}"));
                        }
                        b.press(Key::Back);
                        assert_eq!((b.app.mode_place(), b.app.s == before), ((tab, row), true), "left as it was");
                        b.press(Key::Accept);
                        b.press(Key::Up);
                        b.press(Key::Down);
                        b.press(Key::Down);
                        b.press(Key::Accept);
                        changed.extend(b.app.s.differences(&before));
                        b.app.s = before.clone();
                        b.run(1);
                    }
                    b.press(Key::Down);
                }
                assert_eq!(b.app.mode_place(), (tab, rows - 1), "the last one is the end");
            }
            b.press(Key::Next);
            assert_eq!(b.app.mode_place().0, 0, "round again");
            for key in ["window_mode", "resolution", "frame_rate", "smooth", "exposure", "lens_flares", "interior_light", "upscaler", "sharpening", "frame_generation", "fsr_version", "texture_detail", "anisotropy", "stream_budget", "draw_scale", "crowd_density", "traffic_density", "input", "prompts", "first_person", "anti_lag", "ds_triggers", "pad_full", "glass", "glass_see", "pad_sound", "pad_volume"] {
                assert!(changed.contains(key), "{key} is not changed by it");
            }
            // PLAY asks for the game's folder, as it does in the usual version.
            b.run(30);
            b.press(Key::Start);
            assert_eq!((b.stage(), b.app.dialogs.len()), (Stage::Here, 1));
            b.press(Key::Back);
            assert!(b.app.dialogs.is_empty());
            b.app.root.layer = None;
            b.press(Key::Start);
            assert!(b.app.dialogs.is_empty());
        }
    }

    #[test]
    fn each_setting_is_changed_by_the_pad() {
        each_setting_is_changed(&Lang::ALL[..5], FULL, false);
    }

    #[test]
    fn each_setting_is_changed_by_the_pad_in_the_other_languages() {
        each_setting_is_changed(&Lang::ALL[5..], FULL, false);
    }

    #[test]
    fn each_setting_is_changed_by_the_pad_in_the_smallest_window() {
        each_setting_is_changed(&Lang::ALL[..5], SMALL, false);
    }

    #[test]
    fn each_setting_is_changed_by_the_pad_in_the_smallest_window_in_the_other_languages() {
        each_setting_is_changed(&Lang::ALL[5..], SMALL, false);
    }

    #[test]
    fn each_setting_is_changed_by_the_pad_on_the_whole_screen() {
        each_setting_is_changed(&[Lang::Pt, Lang::De], FULL, true);
    }

    #[test]
    fn a_question_over_it_is_answered_and_the_mouse_works_too() {
        let mut b = opened("mode-ask", FULL, Lang::Pt, false);
        // A quick choice changes nothing in passing, only as it is picked.
        let before = b.app.s.clone();
        b.press(Key::Down);
        b.press(Key::Accept);
        b.press(Key::Down);
        b.press(Key::Back);
        assert!(b.app.s == before);
        // The suggestion for this PC, from its tile: asked, and B is No.
        b.app.s.set("texture_detail", "2 levels down");
        b.press(Key::Right);
        b.press(Key::Accept);
        assert_eq!(b.app.dialogs.len(), 1);
        b.run(6);
        assert!(b.at().is_some());
        b.picture("mode-question");
        let before = b.app.s.clone();
        b.press(Key::Back);
        assert!(b.app.dialogs.is_empty() && b.app.s == before && b.stage() == Stage::Here);
        // A question opens at Yes; No is beside it. START, the shoulders and the middle button do nothing meanwhile.
        for (keys, yes) in [
            (vec![Key::Accept], true),
            (vec![Key::Right, Key::Accept], false),
            (vec![Key::Right, Key::Left, Key::Accept], true),
            (vec![Key::Back], false),
            (vec![Key::Start, Key::Next, Key::Home, Key::Accept], true),
        ] {
            b.app.s.set("extra", "?");
            b.app.ask("Uma pergunta?", Kind::Question, Then::Reco(vec![("extra", "yes".into())]));
            b.run(4);
            for key in &keys {
                b.press(*key);
            }
            assert!(b.app.dialogs.is_empty() && b.app.mode_place() == (0, 3) && b.stage() == Stage::Here, "{keys:?}");
            assert_eq!(b.app.s.get("extra") == "yes", yes, "{keys:?}");
        }
        // A click on a tab, on a row and on its arrow; on a tile.
        b.click(b.middle(egui::Id::unique(("mode_tab", 1))));
        assert_eq!(b.app.mode_place().0, 1, "a tab");
        b.run(20);
        b.click(b.middle(egui::Id::unique(("mode_row", 1usize, 2usize))) - vec2(150.0, 0.0));
        assert_eq!(b.app.mode_place(), (1, 2), "a row");
        let mut before = b.app.s.clone();
        for way in [0usize, 1] {
            b.click(b.middle(egui::Id::unique(("mode_row", 1usize, 2usize)).with(way)));
            assert_eq!(b.app.s.differences(&before).len(), 1, "its arrows");
            before = b.app.s.clone();
        }
        b.click(b.middle(egui::Id::unique(("mode_tab", 0))));
        b.run(20);
        b.click(b.middle(egui::Id::unique(("mode_tile", 5usize))));
        assert!(!b.app.pad_version(), "the way out");
    }

    /// AURIX 0.4.36: the cover: its words open the pages, the name over the rail leads back, and nothing of it is
    /// drawn again while nothing changes.
    #[test]
    fn the_cover_leads_to_the_pages_and_back() {
        for (lang, size) in [(Lang::Pt, vec2(1080.0, 740.0)), (Lang::De, vec2(820.0, 520.0)), (Lang::Ru, vec2(1920.0, 1040.0))] {
            let mut b = Bench::new(&format!("cover-{lang:?}"), size);
            b.app.lang = lang;
            b.app.s.set("perf_last", "v=2;fps=41.0;low=33.0;min=25;cost=1.000;stamp=1798000000;drop=0;gpu=AMD Radeon RX 5700 XT");
            b.app.cover = true;
            b.app.page_at = f64::INFINITY;
            b.run(40);
            b.picture(&format!("cover-{lang:?}"));
            // At rest: no more frames asked for at once.
            let wait = b.last.as_ref().unwrap().viewport_output.values().map(|v| v.repaint_delay).min().unwrap();
            assert!(wait > std::time::Duration::from_millis(100), "{lang:?}: drawn again after {wait:?}");
            let screen = Rect::from_min_size(pos2(0.0, 0.0), size);
            for key in ["cover_settings", "tab_mods", "tab_saves", "tab_logs"] {
                let r = b.ctx.read_response(egui::Id::unique(("cover_nav", key))).unwrap().rect;
                assert!(screen.contains_rect(r) && r.right() <= b.app.nav_end, "{lang:?} {key}");
            }
            // The quick choices open, change a choice, and a click elsewhere closes them.
            let quick = b.middle(egui::Id::unique("cover_quick"));
            assert!(screen.contains(quick));
            b.click(quick);
            b.run(20);
            assert!(b.app.quick);
            b.picture(&format!("cover-quick-{lang:?}"));
            b.click(pos2(size.x - 60.0, 120.0));
            assert!(!b.app.quick && b.app.cover);
            // To a page and back.
            let at = b.middle(egui::Id::unique(("cover_nav", "tab_mods")));
            b.click(at);
            assert!(!b.app.cover && b.app.page == P_MODS);
            let at = b.middle(egui::Id::unique("rail_home"));
            b.click(at);
            assert!(b.app.cover, "{lang:?}");
        }
    }

    /// AURIX 0.4.36: PLAY and STOP are one button: it stays where it is as the game starts and ends.
    #[test]
    fn play_and_stop_are_the_same_button() {
        let mut b = Bench::new("one-button", vec2(1080.0, 740.0));
        for cover in [true, false] {
            b.app.cover = cover;
            let mut at = Vec::new();
            for (running, name) in [(false, "off"), (true, "on")] {
                b.app.game_was_running = running;
                b.app.game_checked = Some(std::time::Instant::now());
                b.run(20);
                b.picture(&format!("play-{}-{name}", if cover { "cover" } else { "page" }));
                at.push(b.app.play_at);
            }
            assert_eq!(at[0], at[1]);
            assert!(at[0].width() > 200.0);
        }
        // Its menu while the game runs: start again.
        b.app.menu_ask = true;
        b.app.game_checked = Some(std::time::Instant::now());
        b.run(20);
        b.picture("play-menu-on");
        b.app.game_was_running = false;
    }

    /// AURIX 0.4.36: how long a frame of the cover and of each page takes to be made, on the processor.
    #[test]
    #[ignore = "a measure, not a check"]
    fn how_long_a_frame_takes() {
        let mut b = Bench::new("frames", vec2(1080.0, 740.0));
        for n in 0..=PAGES.len() {
            b.app.cover = n == PAGES.len();
            if !b.app.cover {
                b.app.go(n);
            }
            b.run(30);
            let mut all: Vec<f64> = (0..240)
                .map(|_| {
                    let from = std::time::Instant::now();
                    b.pass(Vec::new());
                    let out = b.last.as_ref().unwrap();
                    let _ = b.ctx.tessellate(out.shapes.clone(), 1.0);
                    from.elapsed().as_secs_f64() * 1000.0
                })
                .collect();
            all.sort_by(f64::total_cmp);
            println!("{:>10}: {:.2} ms, 1 in 100 over {:.2}, worst {:.2}", if n == PAGES.len() { "cover" } else { PAGES[n].0 }, all[120], all[237], all[239]);
        }
    }

    #[test]
    fn a_see_through_windows_page_leaves_no_bare_corner() {
        let mut b = Bench::new("corner", FULL);
        b.app.glass = true;
        b.run(30);
        b.picture("glass");
        let px = b.painted();
        let at = |x: usize, y: usize| px[y * FULL.x as usize + x];
        let (x, y) = (RAIL_W as usize, super::super::chrome::BAR_H as usize);
        let frame = at(x - 3, y + 2);
        assert!((0..3).all(|n| at(x + n, y).iter().zip(frame).all(|(a, b)| (a - b).abs() < 1.5)), "{:?} {frame:?}", at(x, y));
        // The version for a pad is as see-through, on the whole screen too.
        for full in [false, true] {
            let mut b = with_pad("glass", FULL, Lang::Pt, full);
            b.app.glass = true;
            b.press(Key::Home);
            b.run(5);
            b.press(Key::Accept);
            b.run(60);
            b.picture(if full { "glass-pad-full" } else { "glass-pad" });
            let px = b.painted();
            // (Less than the opaque page's own dark: the rest is what is behind.)
            assert!(px.iter().any(|p| p[..3].iter().all(|v| *v < 24.0)), "nothing shows through");
        }
    }
}
