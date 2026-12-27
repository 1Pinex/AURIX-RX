//! The pages: Play, the settings (Display, Upscaling, Quality, Controls, Advanced) and System.
//! A search, or "changed only", draws the settings' rows one page after the other, those that
//! match ([`App::found`]).

use super::widgets::*;
use super::*;

/// A setting's row as [`App::option`] draws it.
struct Opt<'a> {
    key: &'static str,
    title: &'a str,
    note: &'a str,
}

/// The upscalers' modes, as `upscaler` names them.
pub(super) const MODES: [(&str, &str); 4] = [("native", "m_native"), ("quality", "m_quality"), ("balanced", "m_balanced"), ("performance", "m_performance")];

/// The note of an upscaler's maker (`fsr`: AMD's files are there), and of a frame generator's.
pub(super) fn upscaler_note(maker: &str, fsr: bool) -> &'static str {
    match maker {
        "fsr" if !fsr => "no_fsr",
        "fsr" => "up_fsr_note",
        "xess" => "up_xess_note",
        "dlss" => "up_dlss_note",
        _ => "up_game_note",
    }
}

pub(super) fn framegen_note(maker: &str, times: &str) -> &'static str {
    match maker {
        "off" => "fg_off_note",
        "mvfg" => "fg_mvfg_note",
        "xess" => "fg_xess_note",
        // AURIX 0.4.32: AMD's runtime makes 2x at most; more is MVFG's.
        "fsr" if times != "2x" => "fg_fsr_more_note",
        _ => "fg_fsr_note",
    }
}

/// The glyph of something to download first.
const GET: &str = "\u{E896}";

/// A part of the launcher that is downloaded: how it is, and what gets it.
struct Part {
    set: Option<deps::Set>,
    name: &'static str,
    note: &'static str,
    /// Where it is, once there.
    place: String,
    state: PartState,
}

#[derive(Clone, Copy, PartialEq)]
enum PartState {
    There,
    /// Not there, and worth having.
    Missing,
    /// The game does not start without it.
    Needed,
    /// Not there, for who wants it (never marked).
    Extra,
}

impl App {
    // ---- rows ----

    pub(super) fn filtering(&self) -> bool {
        self.find_changed || !self.find.trim().is_empty()
    }

    /// The keys of a page's choices (`None`: every settings page's) that are not at their default.
    pub(super) fn changed_keys(&self, page: Option<&str>) -> Vec<&'static str> {
        PAGE_KEYS.iter().filter(|(p, _)| page.is_none_or(|x| x == *p)).flat_map(|(_, keys)| keys.iter().copied()).filter(|k| self.s.get(k) != crate::settings::default_of(k)).collect()
    }

    /// Whether a row is shown: always, or when it matches the search and "changed only".
    fn found(&self, key: &str, title: &str, note: &str) -> bool {
        if !self.filtering() {
            return true;
        }
        if self.find_changed && self.s.get(key) == crate::settings::default_of(key) {
            return false;
        }
        let want = plain(self.find.trim());
        let hay = plain(&format!("{title} {note} {}", self.label_of(key, self.s.get(key))));
        want.split_whitespace().all(|w| hay.contains(w))
    }

    /// A section's title; while searching it waits for the first row found under it.
    fn section(&mut self, ui: &mut egui::Ui, key: &str, first: bool) {
        if self.filtering() {
            self.find_section = Some(self.t(key));
        } else {
            head(ui, self.t(key), first);
        }
    }

    /// A row of a setting, if it is to be shown: with its "new" tag and its arrow back to the
    /// default; the control changes the choice given to it.
    fn option(&mut self, ui: &mut egui::Ui, o: &Opt<'_>, control: impl FnOnce(&mut egui::Ui, &mut String)) {
        if !self.found(o.key, o.title, o.note) {
            return;
        }
        if let Some(s) = self.find_section.take() {
            let title = format!("{}  \u{203A}  {s}", self.t(self.find_page));
            head(ui, &title, !self.find_any);
        }
        self.find_any = true;
        let before = self.s.get(o.key).to_owned();
        let default = crate::settings::default_of(o.key);
        let reset = (before != default).then(|| {
            let label = self.label_of(o.key, default);
            format!("{}: {}", self.t("row_reset"), if label.is_empty() { "—" } else { label.as_str() })
        });
        let extra = Extra { new: self.new_word(o.key), reset };
        let mut now = before.clone();
        let (r, back) = row(ui, o.title, o.note, true, &extra, |ui| control(ui, &mut now));
        self.seen(ui, o.key, r);
        if back {
            now = default.to_owned();
        }
        if now != before {
            self.s.set(o.key, now);
        }
    }

    /// The "new" tag's word for a row's key, while it is new or was when the page was opened.
    fn new_word(&self, key: &str) -> Option<&'static str> {
        (news::is_fresh(&self.s, key) || self.news_shown.contains(key)).then(|| self.t("new"))
    }

    /// A row was drawn at `r`: if it is new, it counts as seen after a moment on the screen; and
    /// if it is the one a link led to, the page goes there.
    fn seen(&mut self, ui: &egui::Ui, key: &'static str, r: Rect) {
        if self.lead == Some(key) {
            ui.scroll_to_rect(r.expand(12.0), Some(Align::Center));
            self.lead = None;
        }
        if !news::is_fresh(&self.s, key) || !ui.clip_rect().contains(r.center()) {
            return;
        }
        let now = ui.input(|i| i.time);
        let since = *self.news_since.entry(key).or_insert(now);
        if now - since >= news::SEEN_AFTER_S {
            news::mark(&mut self.s, key, paths::AURIX_VERSION);
            // The tag stays while the page is open; the count in the rail is gone.
            self.news_shown.insert(key);
        } else {
            ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(news::SEEN_AFTER_S - (now - since) + 0.05));
        }
    }

    fn switch(&mut self, ui: &mut egui::Ui, key: &'static str, title: &str, note: &str) {
        let (title, note) = (self.t(title), self.t(note));
        self.option(ui, &Opt { key, title, note }, |ui, v| {
            let mut on = v == "on";
            if toggle(ui, &mut on) {
                *v = if on { "on" } else { "off" }.to_owned();
            }
        });
    }

    fn choice(&mut self, ui: &mut egui::Ui, key: &'static str, title: &str, note: &str) {
        let (values, labels) = self.choices(key);
        // An unknown value (an older one) is the first.
        if !values.is_empty() && !values.iter().any(|v| v == self.s.get(key)) {
            self.s.set(key, values[0].clone());
        }
        let (title, note) = (self.t(title), if note.is_empty() { "" } else { self.t(note) });
        let room = ui.available_width() * 0.6;
        self.option(ui, &Opt { key, title, note }, |ui, cur| {
            // A few short choices: side by side, each in view, one click; more, or longer, a list.
            let items: Vec<Seg> = values.iter().zip(&labels).map(|(v, l)| Seg::new(l.clone(), v == cur)).collect();
            if (2..=4).contains(&values.len()) && segmented_w(ui, &items) <= room.min(430.0) {
                if let Some(n) = segmented(ui, key, &items) {
                    *cur = values[n].clone();
                }
            } else {
                picker(ui, key, &values, &labels, cur, 226.0);
            }
        });
    }

    /// 0 to 1 since the page was opened, over `secs`.
    pub(super) fn entered(&self, ui: &egui::Ui, secs: f64) -> f32 {
        let t = ((ui.input(|i| i.time) - self.page_at) / secs).clamp(0.0, 1.0) as f32;
        if t < 1.0 {
            ui.ctx().request_repaint();
        }
        1.0 - (1.0 - t).powi(3)
    }

    // ---- Play ----

    pub(super) fn page_game(&mut self, ui: &mut egui::Ui) {
        if let Check::New(r) = &self.check {
            let title = fmt(self.t("home_upd"), &[&r.version_text()]);
            let (note, label) = (self.t("home_upd_note"), self.t("b_upd_restart"));
            let mut go = false;
            card(ui, &title, note, self.task.is_none(), |ui| go = button(ui, label, true, 150.0, 36.0).clicked());
            if go {
                self.on_update();
            }
            ui.add_space(14.0);
        }
        self.news_card(ui);
        self.perf_panel(ui);
        head(ui, self.t("grp_game"), false);
        // The game folder: its name and note, then a field and Browse.
        let mut dir = self.s.get("game_dir").to_owned();
        let mut browse = false;
        let r = egui::Frame::new().inner_margin(egui::Margin::symmetric(2, 12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(RichText::new(self.t("game_folder")).font(title_font()));
            let (note, ink) = match self.game_state() {
                GameExe::Ok => (self.t("game_ok").to_owned(), c::GOOD),
                GameExe::Empty(n) => (fmt(self.t("game_empty"), &[&paths::format_bytes(n)]), c::BAD),
                GameExe::Cloud => (self.t("game_cloud").to_owned(), c::BAD),
                GameExe::Missing if dir.trim().is_empty() => (self.t("browse_desc").to_owned(), c::NOTE),
                GameExe::Missing => (self.t("game_wrong").to_owned(), c::BAD),
            };
            ui.add(egui::Label::new(RichText::new(note).font(desc()).color(ink)).wrap());
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let bw = text_w(ui, self.t("browse"), strong()) + 32.0;
                ui.add_sized(vec2(ui.available_width() - bw - 10.0, 36.0), egui::TextEdit::singleline(&mut dir).font(body()).align(Align2::LEFT_CENTER).margin(vec2(12.0, 8.0)));
                browse = button(ui, self.t("browse"), false, bw, 36.0).clicked();
            });
        });
        ui.painter().hline(ui.max_rect().x_range(), r.response.rect.bottom() + 0.5, Stroke::new(1.0, c::LINE));
        ui.add_space(1.0);
        if browse && self.folder_rx.is_none() {
            let (tx, rx) = channel();
            let (title, start) = (self.t("browse_desc"), dir.clone());
            std::thread::spawn(move || {
                let _ = tx.send(paths::pick_folder(title, &start));
            });
            self.folder_rx = Some(rx);
        }
        self.s.set("game_dir", dir.trim_end_matches('\\'));
        // The suggestion for this PC.
        let note = match &self.hw {
            Some(hw) => fmt(
                self.t("reco_note"),
                &[&gpu_short(&hw.gpu), &format!("{:.0}", hw.vram_gb), &hw.screen_w.to_string(), &hw.screen_h.to_string(), &hw.hz.to_string(), &format!("{:.0}", hw.ram_gb)],
            ),
            None => self.t("reco_wait").to_owned(),
        };
        let mut reco = false;
        let has_hw = self.hw.is_some();
        card(ui, self.t("reco"), &note, true, |ui| {
            ui.add_enabled_ui(has_hw, |ui| reco = button(ui, self.t("b_reco"), false, 120.0, 36.0).clicked());
        });
        if reco {
            self.recommend(false);
        }
        self.choice(ui, "console", "console", "console_note");
        self.choice(ui, "language", "game_language", "game_language_note");
        // AURIX 0.4.34: the opening movie skipped, straight to the menu (`AURIX_SKIP_INTRO`); off by default.
        self.choice(ui, "skip_intro", "skip_intro", "skip_intro_note");
    }

    /// What the last update brought and is not seen yet, each line a way to it.
    fn news_card(&mut self, ui: &mut egui::Ui) {
        let items = news::fresh(&self.s);
        if items.is_empty() {
            return;
        }
        let mut go = None;
        let mut all = false;
        egui::Frame::new().fill(c::RAISE).corner_radius(CornerRadius::same(14)).inner_margin(egui::Margin { left: 18, right: 10, top: 12, bottom: 10 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(fmt(self.t("nw_title"), &[paths::AURIX_VERSION])).font(head_font(15.0)).color(c::TEXT));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| all = quiet_button(ui, "", self.t("nw_seen"), 30.0).clicked());
            });
            ui.spacing_mut().item_spacing.y = 0.0;
            for i in &items {
                let Some(p) = PAGES.iter().position(|p| p.0 == i.page) else { continue };
                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width() - 8.0, 32.0), Sense::click());
                let t = fade(ui, resp.id, resp.hovered());
                ui.painter().rect_filled(r.expand2(vec2(8.0, 0.0)), CornerRadius::same(8), c::RAISE_HI.gamma_multiply(t));
                ui.painter().circle_filled(pos2(r.left() + 4.0, r.center().y), 3.5, c::ACCENT);
                let place = format!("{}  \u{203A}", self.t(PAGES[p].1));
                let pw = text_w(ui, &place, strong());
                paint_text(ui, pos2(r.right() - 2.0, r.center().y), Align2::RIGHT_CENTER, &place, strong(), mix(c::MUTED, c::TEXT, t));
                paint_cut(ui, pos2(r.left() + 18.0, r.center().y - 9.0), self.t(i.line), body(), c::TEXT, r.width() - pw - 44.0);
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    go = Some((p, i.key));
                }
            }
        });
        ui.add_space(12.0);
        if all {
            news::mark_all(&mut self.s, paths::AURIX_VERSION);
        }
        if let Some((p, key)) = go {
            self.go(p);
            self.lead = Some(key);
        }
    }

    /// The frame rate expected with these settings, the one measured (live while the game runs,
    /// else the last session's) and the video memory they need, in one panel.
    fn perf_panel(&mut self, ui: &mut egui::Ui) {
        let (gpu, vram) = self.hw.as_ref().map_or((String::new(), 0.0), |h| (h.gpu.clone(), h.vram_gb));
        let last = perf::Last::from_text(self.s.get("perf_last"));
        let est = self.estimate();
        let fit = perf::vram_fit(&self.s, vram, self.screen(), self.has_ray_tracing());
        // One scale for both frame rates, so that their bars compare: up to 60, or more where
        // they go over it.
        let top = est.as_ref().map_or(0.0, |e| e.hi).max(last.as_ref().map_or(0.0, |l| l.fps)).max(self.live.as_ref().and_then(|m| m.last).unwrap_or(0.0));
        let scale = if top <= 60.0 { 60.0 } else { (top / 30.0).ceil() * 30.0 } as f32;
        let w = ui.available_width();
        let (r, _) = ui.allocate_exact_size(vec2(w, 132.0), Sense::hover());
        ui.painter().rect_filled(r, CornerRadius::same(14), c::RAISE);
        let cw = w / 3.0;
        for n in 1..3 {
            ui.painter().vline(r.left() + cw * n as f32, r.y_range().shrink(18.0), Stroke::new(1.0, c::LINE));
        }
        let cell = |n: usize| Rect::from_min_size(pos2(r.left() + cw * n as f32 + 18.0, r.top() + 16.0), vec2(cw - 36.0, 100.0));
        let id = egui::Id::unique("perf");
        let grow = self.entered(ui, 0.5);
        // 1: the estimate.
        let a = cell(0);
        match &est {
            Some(e) => {
                let lo = ease(ui, id.with("lo"), e.lo as f32, 0.35);
                let hi = ease(ui, id.with("hi"), e.hi as f32, 0.35);
                let sub = if e.mult > 1.0 {
                    let (x, y) = e.shown();
                    fmt(self.t("perf_est_fg"), &[&format!("{x:.0}–{y:.0}"), &self.label_of("frame_generation", self.s.get("frame_generation"))])
                } else if let Some(cap) = e.capped {
                    fmt(self.t("perf_est_cap"), &[&format!("{cap:.0}")])
                } else if e.calibrated {
                    self.t("perf_est_cal").to_owned()
                } else {
                    fmt(self.t("perf_est_model"), &[&gpu_short(&gpu)])
                };
                self.figure(ui, a, self.t("perf_est"), &format!("{lo:.0}–{hi:.0}"), "FPS", &sub);
                bar(ui, track(a), lo / scale * grow, hi / scale * grow, c::TEXT);
            }
            None => {
                let sub = if self.hw.is_none() { self.t("reco_wait") } else { self.t("perf_est_none") };
                self.figure(ui, a, self.t("perf_est"), "—", "", sub);
                bar(ui, track(a), 0.0, 0.0, c::TEXT);
            }
        }
        // 2: live, else the last session: the average, and its slowest hundredth as a mark.
        let b = cell(1);
        let (title, fps, low, sub) = if let Some(m) = &self.live {
            let sub = match (m.last_ms, m.low) {
                (Some(ms), Some(low)) => fmt(self.t("perf_live_sub"), &[&self.dec(ms, 1), &format!("{low:.0}")]),
                (Some(ms), None) => format!("{} ms", self.dec(ms, 1)),
                _ => self.t("perf_live_wait").to_owned(),
            };
            (self.t("perf_live"), m.last, m.low, sub)
        } else if let Some(l) = &last {
            let low = l.low.map_or("—".to_owned(), |v| format!("{v:.0}"));
            (self.t("perf_last"), Some(l.fps), l.low, fmt(self.t("perf_last_sub"), &[&low, &format!("{:.0}", l.minutes)]))
        } else {
            (self.t("perf_last"), None, None, self.t("perf_last_none").to_owned())
        };
        let shown = ease(ui, id.with("fps"), fps.unwrap_or(0.0) as f32, 0.35);
        let number = if fps.is_some() { format!("{shown:.0}") } else { "—".to_owned() };
        self.figure(ui, b, title, &number, if fps.is_some() { "FPS" } else { "" }, &sub);
        let tb = track(b);
        bar(ui, tb, 0.0, shown / scale * grow, c::TEXT);
        if let Some(low) = low {
            let x = tb.left() + tb.width() * (low as f32 / scale).clamp(0.0, 1.0) * grow;
            ui.painter().rect_filled(Rect::from_center_size(pos2(x, tb.center().y), vec2(3.0, 12.0)), CornerRadius::same(1), c::ACCENT);
        }
        if let Some(m) = &self.live {
            sparkline(ui, Rect::from_min_max(pos2(b.center().x + 8.0, b.top() + 26.0), pos2(b.right(), b.top() + 56.0)), &m.recent, c::ACCENT);
        }
        // 3: the video memory.
        let v = cell(2);
        let (sub, tone) = match fit.verdict {
            perf::Verdict::Unknown => (self.t("fit_unknown"), c::SUBTLE),
            perf::Verdict::Fits => (self.t("fit_fits"), c::GOOD),
            perf::Verdict::Tight => (self.t("fit_tight"), c::WARN),
            perf::Verdict::Over => (self.t("fit_over"), c::BAD),
        };
        if fit.verdict == perf::Verdict::Unknown {
            self.figure(ui, v, self.t("perf_vram"), "—", "", sub);
            bar(ui, track(v), 0.0, 0.0, tone);
        } else {
            let total = ease(ui, id.with("vram"), fit.total as f32, 0.35);
            self.figure(ui, v, self.t("perf_vram"), &self.dec(f64::from(total), 1), &fmt(self.t("perf_vram_of"), &[&self.dec(fit.budget, 1)]), sub);
            bar(ui, track(v), 0.0, total / fit.budget.max(0.1) as f32 * grow, tone);
        }
    }

    /// A panel's figure: what it is, the number with its unit, the line under its bar.
    fn figure(&self, ui: &egui::Ui, r: Rect, title: &str, number: &str, unit: &str, sub: &str) {
        paint_cut(ui, r.left_top(), title, font(12.5, "semibold"), c::MUTED, r.width());
        let n = paint_text(ui, pos2(r.left() - 1.0, r.top() + 19.0), Align2::LEFT_TOP, number, head_font(27.0), c::TEXT);
        paint_text(ui, pos2(n.right() + 6.0, n.bottom() - 6.0), Align2::LEFT_BOTTOM, unit, strong(), c::MUTED);
        paint_cut(ui, pos2(r.left(), r.bottom() - 16.0), sub, small(), c::NOTE, r.width());
    }

    pub(super) fn estimate(&self) -> Option<perf::Estimate> {
        let h = self.hw.as_ref().filter(|h| !h.gpu.is_empty())?;
        let last = perf::Last::from_text(self.s.get("perf_last"));
        perf::estimate(&self.s, &h.gpu, h.vram_gb, (h.screen_w, h.screen_h), self.threads, last.as_ref())
    }

    /// What these settings cost: the video memory in its pieces against the card's, the frame
    /// rate expected, and "Trim to fit" / "Undo". Not while searching.
    fn cost_panel(&mut self, ui: &mut egui::Ui) {
        if self.filtering() {
            return;
        }
        let vram = self.hw.as_ref().map_or(0.0, |h| h.vram_gb);
        let screen = self.screen();
        let fit = perf::vram_fit(&self.s, vram, screen, self.has_ray_tracing());
        if fit.verdict == perf::Verdict::Unknown {
            return;
        }
        let est = self.estimate();
        let (mut trim, mut undo) = (false, false);
        egui::Frame::new().fill(c::RAISE).corner_radius(CornerRadius::same(14)).inner_margin(egui::Margin::symmetric(18, 14)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(self.t("perf_vram")).font(strong()).color(c::TEXT));
                ui.label(RichText::new(fmt(self.t("fit_usable"), &[&self.dec(fit.total, 1), &self.dec(fit.budget, 1)])).font(body()).color(c::MUTED));
                if let Some(e) = &est {
                    let (x, y) = e.shown();
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(format!("{x:.0}–{y:.0}")).font(strong()).color(c::TEXT));
                        ui.label(RichText::new(self.t("perf_est")).font(body()).color(c::MUTED));
                    });
                }
            });
            ui.add_space(8.0);
            let w = ui.available_width();
            let (r, _) = ui.allocate_exact_size(vec2(w, 10.0), Sense::hover());
            let scale = fit.total.max(fit.vram).max(0.1);
            let p = ui.painter();
            p.rect_filled(r, CornerRadius::same(5), c::WELL);
            let shades = [1.0f32, 0.72, 0.52, 0.86, 0.38, 0.62, 0.95];
            let tone = match fit.verdict {
                perf::Verdict::Over => c::BAD,
                perf::Verdict::Tight => c::WARN,
                _ => c::GOOD,
            };
            let shade = |i: usize| mix(c::WELL, tone, shades[i % shades.len()]);
            let mut x = r.left();
            let n = fit.pieces.len();
            for (i, (key, gb)) in fit.pieces.iter().enumerate() {
                let pw = ease(ui, egui::Id::unique(("piece", *key)), (*gb / scale) as f32 * w, 0.25);
                let seg = Rect::from_min_size(pos2(x, r.top()), vec2((pw - 2.0).max(1.0), r.height()));
                let (l, e) = (if i == 0 { 5 } else { 1 }, if i + 1 == n { 5 } else { 1 });
                p.rect_filled(seg, CornerRadius { nw: l, sw: l, ne: e, se: e }, shade(i));
                x += pw;
            }
            // The usable share's edge.
            let lim = r.left() + (fit.budget / scale) as f32 * w;
            p.vline(lim, (r.top() - 3.0)..=(r.bottom() + 3.0), Stroke::new(2.0, c::TEXT));
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for (i, (key, gb)) in fit.pieces.iter().enumerate() {
                    let (dot, _) = ui.allocate_exact_size(vec2(8.0, 16.0), Sense::hover());
                    ui.painter().circle_filled(dot.center(), 3.5, shade(i));
                    ui.label(RichText::new(format!("{} {}", self.t(key), self.dec(*gb, 1))).font(small()).color(c::MUTED));
                    ui.add_space(8.0);
                }
            });
            // The last session's card filled and the layer took the streamed textures lower by
            // itself (`card memory: full` in its log): said here, where the settings that keep
            // the card under its limit are.
            let dropped = perf::Last::from_text(self.s.get("perf_last")).map_or(0, |l| l.dropped);
            if dropped > 0 {
                ui.add_space(6.0);
                let key = if dropped >= 2 { "fit_dropped_2" } else { "fit_dropped_1" };
                ui.label(RichText::new(self.t(key)).font(small()).color(c::WARN));
            }
            // AURIX 0.4.34: other programs holding the card's memory (a video wallpaper, the
            // driver's recorder, a browser) shrink what Windows gives the game: said by name
            // from half a GB on (`crate::gpumem`).
            let others = crate::gpumem::others();
            let held = crate::gpumem::total(&others);
            if held >= 0.5 {
                let names: Vec<String> = others.iter().take(3).map(|h| format!("{} {}", h.name, self.dec(h.gb, 1))).collect();
                ui.add_space(6.0);
                ui.label(RichText::new(fmt(self.t("fit_others"), &[&self.dec(held, 1), &names.join(" · ")])).font(small()).color(c::WARN));
            }
            let can_trim = fit.verdict == perf::Verdict::Over && !perf::trim_to_fit(&self.s, vram, screen, self.has_ray_tracing()).is_empty();
            if can_trim || self.trim_undo.is_some() {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if can_trim {
                        trim = button(ui, self.t("fit_trim"), true, 120.0, 32.0).on_hover_text(self.t("fit_trim_tip")).clicked();
                    }
                    if self.trim_undo.is_some() {
                        undo = button(ui, self.t("fit_undo"), false, 90.0, 32.0).clicked();
                    }
                });
            }
        });
        ui.add_space(10.0);
        if trim {
            self.trim(vram, screen);
        }
        if undo && let Some(back) = self.trim_undo.take() {
            for (k, v) in back {
                self.s.set(k, v);
            }
        }
    }

    fn trim(&mut self, vram: f64, screen: (u32, u32)) {
        let changes = perf::trim_to_fit(&self.s, vram, screen, self.has_ray_tracing());
        if changes.is_empty() {
            return;
        }
        let mut back = self.trim_undo.take().unwrap_or_default();
        let mut said = Vec::new();
        for (k, v, old) in changes {
            if !back.iter().any(|(bk, _)| *bk == k) {
                back.push((k, old));
            }
            let title = match k {
                "frame_generation" => "framegen",
                "texture_detail" => "texture",
                "stream_budget" => "budget",
                "crowd_density" => "crowd",
                "traffic_density" => "traffic",
                other => other,
            };
            said.push(format!("{} → {}", self.t(title), self.label_of(k, &v)));
            self.s.set(k, v);
        }
        self.trim_undo = Some(back);
        self.say(fmt(self.t("fit_trimmed"), &[&said.join("\n")]), Kind::Info);
    }

    // ---- the settings ----

    /// The settings' rows that match the search, one page after the other.
    pub(super) fn page_found(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        self.find_any = false;
        for p in P_SETTINGS.0..=P_SETTINGS.1 {
            self.find_page = PAGES[p].1;
            self.settings_page(ui, ctx, p);
        }
        self.find_section = None;
        if !self.find_any {
            ui.add_space(30.0);
            let key = if self.find.trim().is_empty() { "find_none_changed" } else { "find_none" };
            ui.vertical_centered(|ui| ui.label(RichText::new(self.t(key)).font(body()).color(c::MUTED)));
        }
    }

    pub(super) fn settings_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: usize) {
        match PAGES[p].0 {
            "display" => self.page_display(ui),
            "upscaling" => self.page_upscaling(ui),
            "quality" => self.page_quality(ui),
            "controls" => self.page_controls(ui),
            _ => self.page_advanced(ui, ctx),
        }
    }

    fn page_display(&mut self, ui: &mut egui::Ui) {
        self.section(ui, "grp_window", true);
        self.choice(ui, "window_mode", "window", "window_note");
        self.choice(ui, "resolution", "resolution", "resolution_note");
        self.choice(ui, "frame_rate", "rate", "rate_note");
        self.choice(ui, "smooth", "smooth", "smooth_note");
        self.section(ui, "grp_image", false);
        let (title, note) = (self.t("exposure"), self.t("exposure_note"));
        let comma = self.lang.marks().1.to_string();
        self.option(ui, &Opt { key: "exposure", title, note }, |ui, v| {
            let mut tenths = (v.parse::<f64>().unwrap_or(0.0) * 10.0).round() as i32;
            let before = tenths;
            let shown = if tenths == 0 { "0".to_owned() } else { format!("{:+.1}", f64::from(tenths) / 10.0).replace('.', &comma) };
            let (n, _) = ui.allocate_exact_size(vec2(40.0, 32.0), Sense::hover());
            paint_text(ui, n.right_center(), Align2::RIGHT_CENTER, &shown, strong(), c::TEXT);
            ui.spacing_mut().slider_width = 180.0;
            let r = ui.add(egui::Slider::new(&mut tenths, -20..=20).show_value(false).handle_shape(egui::style::HandleShape::Circle).trailing_fill(true));
            if r.double_clicked() {
                tenths = 0;
            }
            if tenths != before {
                *v = if tenths == 0 { "0".to_owned() } else { format!("{:.1}", f64::from(tenths) / 10.0) };
            }
        });
        self.choice(ui, "lens_flares", "lens_flares", "lens_flares_note");
        self.choice(ui, "interior_light", "interior", "interior_note");
        if !self.filtering() {
            banner(ui, self.t("live_note"), false);
        }
    }

    /// DLSS chosen on a card that has none: the same mode of FSR, as PLAY runs it.
    pub(super) fn no_dlss(&mut self) {
        let dlss = self.has_nvidia || play::helixsr_dll(self.root.layer.as_ref()).is_some();
        if !dlss && let Some(m) = self.s.get("upscaler").strip_prefix("dlss ") {
            let m = m.to_owned();
            self.s.set("upscaler", format!("fsr {m}"));
        }
    }

    /// The upscalers and the frame generators, by their maker first and then by how much.
    fn page_upscaling(&mut self, ui: &mut egui::Ui) {
        let layer = self.root.layer.clone();
        let l = layer.as_ref();
        let fsr = play::has_fsr(l);
        self.cost_panel(ui);
        if !self.filtering() {
            self.presets(ui);
        }
        self.section(ui, "grp_aa", false);
        let helixsr = !self.has_nvidia && play::helixsr_dll(l).is_some();
        let dlss = self.has_nvidia || helixsr;
        self.no_dlss();
        let cur = self.s.get("upscaler").to_owned();
        let (maker, mode) = cur.split_once(' ').unwrap_or(("fsr", "native"));
        let mut want: Option<deps::Set> = None;
        let xess = if play::has_xess_sr(l) { "" } else { GET };
        let mut makers = vec![("fsr", "AMD FSR", ""), ("xess", "Intel XeSS", xess)];
        if dlss {
            makers.push(("dlss", if helixsr { "DLSS (HelixSR)" } else { "NVIDIA DLSS" }, ""));
        }
        makers.push(("game", self.t("up_game"), ""));
        let (title, get_tip) = (self.t("upscaler"), self.t("get_first"));
        let note = self.t(upscaler_note(maker, fsr));
        self.option(ui, &Opt { key: "upscaler", title, note }, |ui, v| {
            let Some((id, mark)) = maker_seg(ui, "upscaler_maker", &makers, maker, get_tip) else { return };
            if !mark.is_empty() {
                want = Some(deps::Set::Xess);
            } else if id == "game" {
                play::GAME_NATIVE.clone_into(v);
            } else if id != maker {
                // The same mode from one maker to the other; from the game's own, Quality.
                *v = format!("{id} {}", if maker == "game" { "quality" } else { mode });
            }
        });
        // Its arrow and its tag are the row's above: here only the mode.
        let out = perf::output_size(&self.s, self.screen());
        let now = self.s.get("upscaler").to_owned();
        let scale = perf::render_scale(&now);
        let size = |n: u32| format!("{:.0}", f64::from(n) * scale);
        let mut note = fmt(self.t("up_mode_note"), &[&size(out.0), &size(out.1), &out.0.to_string(), &out.1.to_string()]);
        // AURIX 0.4.34: the whole picture drawn on a card without mesh shaders: an RX 5700 XT
        // with the game's own at its full size ran the street at 13 to 21 frames a second
        // (24/12/2026). Said under the choice; nothing is changed for the player.
        let slow = self.hw.as_ref().is_some_and(|hw| system::no_mesh_shaders(&hw.gpu.to_ascii_uppercase()));
        if slow && scale >= 0.99 {
            note = format!("{note} {}", self.t("native_slow_card_note"));
        }
        let modes: Vec<(String, &str)> = match now.split_once(' ') {
            Some((m, _)) if m != "game" => MODES.iter().map(|(id, key)| (format!("{m} {id}"), self.t(key))).collect(),
            _ => vec![(play::GAME_NATIVE.to_owned(), self.t("m_game_full")), ("game taa".to_owned(), self.t("m_game_own"))],
        };
        let title = self.t("up_mode");
        if !self.filtering() {
            let items: Vec<Seg> = modes.iter().map(|(v, l)| Seg::new(*l, *v == now)).collect();
            let mut picked = None;
            card(ui, title, &note, true, |ui| picked = segmented(ui, "upscaler_mode", &items));
            if let Some(n) = picked {
                self.s.set("upscaler", modes[n].0.clone());
            }
        }
        // HelixSR's Preset K, once its setup built it: which of HelixSR's networks runs DLSS.
        if !self.has_nvidia && play::helixsr_k_dll(l).is_some() {
            self.choice(ui, "dlss_model", "dlss_model", "dlss_model_note");
        }
        self.choice(ui, "fsr_version", "fsr_version", "fsr_version_note");
        self.choice(ui, "sharpening", "sharpening", "sharpening_note");

        self.section(ui, "grp_framegen", false);
        let cur = self.s.get("frame_generation").to_owned();
        let (maker, times) = cur.split_once(' ').unwrap_or(("off", "2x"));
        let xess = if play::has_xess(l) { "" } else { GET };
        let mut makers = vec![("off", self.t("fg_off"), ""), ("fsr", "AMD FSR", ""), ("mvfg", "MVFG", ""), ("xess", "Intel XeSS", xess)];
        if self.has_nvidia {
            makers.push(("dlss", "DLSS", ""));
        }
        let title = self.t("framegen");
        // AURIX 0.4.34: on a card without mesh shaders (RX 5000, Vega, Polaris, GTX) the frame is
        // the processor's, and frame generation took real frames away and added about 70 ms
        // (an RX 5700 XT at 19 frames a second with FSR 2x, 24/12/2026): said under the choice
        // while it is on. Nothing is changed for the player.
        let slow = self.hw.as_ref().is_some_and(|hw| system::no_mesh_shaders(&hw.gpu.to_ascii_uppercase()));
        let note = if slow && maker != "off" {
            format!("{} {}", self.t(framegen_note(maker, times)), self.t("fg_slow_card_note"))
        } else {
            self.t(framegen_note(maker, times)).to_owned()
        };
        let note = note.as_str();
        self.option(ui, &Opt { key: "frame_generation", title, note }, |ui, v| {
            let Some((id, mark)) = maker_seg(ui, "framegen_maker", &makers, maker, get_tip) else { return };
            if !mark.is_empty() {
                want = Some(deps::Set::Xess);
            } else if id == "off" {
                "off".clone_into(v);
            } else if id != maker {
                *v = format!("{id} {}", if id == "dlss" { "2x" } else { times });
            }
        });
        let now = self.s.get("frame_generation").to_owned();
        if !self.filtering() && let Some((m, _)) = now.split_once(' ').filter(|(m, _)| matches!(*m, "fsr" | "mvfg" | "xess")) {
            let items: Vec<Seg> = ["2", "3", "4"].iter().map(|n| Seg::new(format!("{n}×"), now == format!("{m} {n}x"))).collect();
            let mut picked = None;
            card(ui, self.t("fg_times"), self.t("fg_times_note"), true, |ui| picked = segmented(ui, "framegen_times", &items));
            if let Some(n) = picked {
                self.s.set("frame_generation", format!("{m} {}x", n + 2));
            }
        }
        if let Some(set) = want {
            self.ask(self.t("m_get_xess"), Kind::Question, Then::Deps(vec![set]));
        }
    }

    /// The quick choices, for the upscaler or for a small card: each one's segment and what it sets.
    pub(super) fn preset_list(&self) -> Vec<(Seg, Vec<(&'static str, &'static str)>)> {
        let fsr = play::has_fsr(self.root.layer.as_ref());
        let base = [("pre_fps", "fsr performance", "v_fsr_performance"), ("pre_balanced", "fsr quality", "v_fsr_quality"), ("pre_best", "fsr native", "v_fsr_native")];
        let own = Seg { tip: self.t("pre_aurix_tip").to_owned(), ..Seg::new(self.t("pre_aurix"), self.s.get("upscaler") == play::GAME_NATIVE) };
        let mut items = vec![(own, vec![("upscaler", play::GAME_NATIVE)])];
        for (key, value, label) in base {
            let sel = self.s.get("upscaler") == value && self.s.get("fsr_version") == "newest" && self.s.get("sharpening") == "default";
            let seg = Seg { enabled: fsr, tip: fmt(self.t("pre_tip"), &[self.t(label)]), ..Seg::new(self.t(key), sel) };
            items.push((seg, vec![("upscaler", value), ("fsr_version", "newest"), ("sharpening", "default")]));
        }
        // One click for the 4 to 6 GB cards (RX 5500, 5600) and the six-core processors.
        const LIGHT: &[(&str, &str)] = &[
            ("upscaler", "fsr performance"),
            ("fsr_version", "newest"),
            ("sharpening", "0.4"),
            ("frame_generation", "off"),
            ("texture_detail", "2 levels down"),
            ("stream_budget", "2000"),
            ("anisotropy", "4"),
            ("draw_scale", "40%"),
            ("crowd_density", "25%"),
            ("traffic_density", "25%"),
        ];
        items.push((Seg { enabled: fsr, tip: self.t("pre_light_tip").to_owned(), ..Seg::new(self.t("pre_light"), LIGHT.iter().all(|&(k, v)| self.s.get(k) == v)) }, LIGHT.to_vec()));
        items
    }

    /// One click for the upscaler, or for a small card.
    fn presets(&mut self, ui: &mut egui::Ui) {
        let items: Vec<Seg> = self.preset_list().into_iter().map(|p| p.0).collect();
        let mut picked = None;
        // AURIX 0.4.31: none of them as it is (a choice changed after one, or an upscaler of its
        // own): a "Custom" tag beside the title and its line under it; the row itself keeps its
        // choices and its place (a choice that came and went moved the picked mark about).
        let custom = !items.iter().any(|i| i.picked);
        let note = if custom { self.t("pre_custom_tip").to_owned() } else { items.iter().find(|i| i.picked).map_or_else(String::new, |i| i.tip.clone()) };
        let extra = Extra { new: custom.then(|| self.t("pre_custom")), reset: None };
        row(ui, self.t("presets_row"), &note, true, &extra, |ui| picked = segmented(ui, "presets", &items));
        if let Some(n) = picked {
            self.take_preset(n);
        }
    }

    /// The quick choice `n` taken, with a note that can put back what it changed.
    pub(super) fn take_preset(&mut self, n: usize) {
        let Some((seg, want)) = self.preset_list().into_iter().nth(n) else { return };
        let undo: Vec<(String, String)> = want.iter().filter(|(k, v)| self.s.get(k) != *v).map(|(k, _)| ((*k).to_owned(), self.s.get(k).to_owned())).collect();
        for (k, v) in want {
            self.s.set(k, v);
        }
        if !undo.is_empty() {
            self.note(fmt(self.t("pre_done"), &[&seg.label]), undo);
        }
    }

    fn page_quality(&mut self, ui: &mut egui::Ui) {
        self.cost_panel(ui);
        self.section(ui, "grp_memory", true);
        self.choice(ui, "texture_detail", "texture", "texture_note");
        self.choice(ui, "anisotropy", "aniso", "aniso_note");
        self.choice(ui, "stream_budget", "budget", "budget_note");
        // AURIX 0.4.34, experimental: the game's own ray tracing on a card that has it; off, the
        // light of cards without it (`LARP_RAY_QUERIES=0`). Only on such a card.
        if self.has_ray_tracing() {
            self.choice(ui, "ray_tracing", "ray_tracing", "ray_tracing_note");
        }
        self.section(ui, "grp_world", false);
        self.choice(ui, "draw_scale", "draw_scale", "draw_scale_note");
        self.choice(ui, "crowd_density", "crowd", "crowd_note");
        self.choice(ui, "traffic_density", "traffic", "traffic_note");
    }

    fn page_controls(&mut self, ui: &mut egui::Ui) {
        self.section(ui, "grp_input", true);
        self.choice(ui, "input", "input", "input_note");
        self.choice(ui, "prompts", "prompts", "prompts_note");
        self.switch(ui, "first_person", "first_person", "first_person_note");
        self.switch(ui, "anti_lag", "antilag", "antilag_note");
        self.section(ui, "grp_mouse", false);
        self.choice(ui, "keyboard", "keyboard", "keyboard_note");
        self.choice(ui, "mouse_sens", "sens", "");
        self.switch(ui, "invert_y", "invert", "invert_note");
        self.section(ui, "grp_pad", false);
        self.switch(ui, "ds_triggers", "triggers", "triggers_note");
        if !self.filtering() {
            banner(ui, self.t("pad_note"), false);
        }
    }

    fn page_advanced(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        self.section(ui, "grp_pipelines", true);
        if !self.filtering() {
            // What is prepared, and a preparation from here (PLAY's menu has it too).
            if self.shaders.is_none() {
                self.read_shaders();
            }
            let note = self.shader_lines().into_iter().map(|(l, _)| l).collect::<Vec<_>>().join("\n");
            let can = self.root.layer.is_some() && self.task.is_none() && !self.game_was_running && self.prep.is_none();
            let extra = Extra { new: self.new_word("shaders"), reset: None };
            let (title, label) = (self.t("t_shaders"), self.t("b_prepare"));
            let mut go = false;
            let (r, _) = row(ui, title, &note, true, &extra, |ui| {
                ui.add_enabled_ui(can, |ui| go = button(ui, label, false, 124.0, 36.0).clicked());
            });
            self.seen(ui, "shaders", r);
            if go {
                self.prepare(ctx, false);
            }
        }
        self.switch(ui, "pipelines_all", "all_pipes", "all_pipes_note");
        self.choice(ui, "pipeline_wait", "wait", "wait_note");
        self.choice(ui, "mesh_batch", "mesh_batch", "mesh_batch_note");
        // AURIX 0.4.32: the launcher's own version for a pad, and the way into it by the mouse.
        self.section(ui, "grp_pad", false);
        self.switch(ui, "pad_mode", "pad_mode", "pad_mode_note");
        if self.s.on("pad_mode") {
            self.switch(ui, "pad_full", "pad_full", "pad_full_note");
            self.switch(ui, "pad_sound", "pad_sound", "pad_sound_note");
            if self.s.on("pad_sound") {
                self.choice(ui, "pad_volume", "pad_volume", "pad_volume_note");
            }
            if !self.filtering() {
                let mut open = false;
                card(ui, self.t("pad_mode_open"), "", true, |ui| open = button(ui, self.t("b_open"), false, 120.0, 36.0).clicked());
                if open {
                    self.open_pad_version(ui, true);
                }
            }
        }
        self.section(ui, "grp_debug", false);
        self.choice(ui, "perf_panel", "perf", "perf_note");
        self.choice(ui, "audio_lock", "audio_lock", "audio_lock_note");
        let (title, note) = (self.t("extra_title"), self.t("extra"));
        if self.filtering() {
            // Too long for a row's control: the search shows what it holds.
            self.option(ui, &Opt { key: "extra", title, note }, |_, _| {});
            return;
        }
        let mut extra = self.s.get("extra").to_owned();
        let r = egui::Frame::new().inner_margin(egui::Margin::symmetric(2, 12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(RichText::new(title).font(title_font()));
            ui.add(egui::Label::new(RichText::new(note).font(desc()).color(c::NOTE)).wrap());
            ui.add_space(8.0);
            ui.add_sized(vec2(ui.available_width(), 36.0), egui::TextEdit::singleline(&mut extra).font(body()).align(Align2::LEFT_CENTER).margin(vec2(12.0, 8.0)));
        });
        ui.painter().hline(ui.max_rect().x_range(), r.response.rect.bottom() + 0.5, Stroke::new(1.0, c::LINE));
        self.s.set("extra", extra.trim());
    }

    // ---- System ----

    /// The parts that are downloaded, as they are in this folder.
    fn parts(&self) -> Vec<Part> {
        let l = self.root.layer.as_ref();
        let part = |there: bool, name, note, set, place: &str, without| Part {
            set: (!there).then_some(set),
            name,
            note,
            place: l.map(|l| l.bin.join(place).display().to_string()).unwrap_or_default(),
            state: if there { PartState::There } else { without },
        };
        let last = if self.has_nvidia {
            part(play::has_dlss(l), "st_dlss", "pt_dlss", deps::Set::Dlss, "dlss", PartState::Missing)
        } else {
            part(play::helixsr_dll(l).is_some(), "st_helixsr", "pt_helixsr", deps::Set::Helixsr, "helixsr", PartState::Extra)
        };
        vec![
            part(play::has_agility(l), "st_agility", "pt_agility", deps::Set::Agility, "D3D12", PartState::Needed),
            part(play::has_fsr(l), "st_fsr", "pt_fsr", deps::Set::Fsr, "fsr", PartState::Missing),
            part(play::has_xess(l) && play::has_xess_sr(l), "st_xess", "pt_xess", deps::Set::Xess, "xess", PartState::Missing),
            last,
        ]
    }

    /// Whether the red mark counts a part: not there, and not declined.
    fn part_marked(&self, p: &Part) -> bool {
        match p.state {
            PartState::Needed => true,
            PartState::Missing => !self.s.get("parts_skipped").split(',').any(|k| k == p.name),
            PartState::There | PartState::Extra => false,
        }
    }

    /// How many parts the red mark counts.
    pub(super) fn parts_to_get(&self) -> usize {
        if self.root.layer.is_none() { 0 } else { self.parts().iter().filter(|p| self.part_marked(p)).count() }
    }

    fn parts_section(&mut self, ui: &mut egui::Ui) {
        head(ui, self.t("grp_parts"), true);
        let busy = self.task.as_ref().and_then(|t| match &t.work {
            Work::Deps(sets) => Some((sets.clone(), t.progress.lock().map(|p| p.clone()).unwrap_or_default())),
            Work::Update(_) => None,
        });
        let can = self.task.is_none() && self.root.layer.is_some();
        let (mut get, mut no) = (None, None);
        for (n, p) in self.parts().into_iter().enumerate() {
            let marked = self.part_marked(&p);
            let extra = Extra { new: if marked { Some(self.t("to_get")) } else if n == 0 { self.new_word("parts") } else { None }, reset: None };
            let here = busy.as_ref().filter(|(sets, _)| p.set.is_some_and(|s| sets.contains(&s))).map(|(_, text)| text.clone());
            let note = here.clone().filter(|t| !t.is_empty()).unwrap_or_else(|| self.t(p.note).to_owned());
            let (there, b_get, b_no) = (self.t("part_there"), self.t("get_it"), self.t("b_later"));
            let tip = match p.set {
                Some(deps::Set::Agility) => format!("{}\n{}", self.t("get_it_tip"), paths::AGILITY_PAGE),
                Some(deps::Set::Fsr) => format!("{}\n{}", self.t("get_it_tip"), paths::FSR_PAGE),
                Some(deps::Set::Dlss) => format!("{}\n{}", self.t("get_it_tip"), paths::DLSS_PAGE),
                Some(deps::Set::Xess) => format!("{}\n{}", self.t("get_it_tip"), paths::XESS_PAGE),
                Some(deps::Set::Helixsr) => format!("{}\n{}", self.t("helixsr_tip"), paths::HELIXSR_PAGE),
                None => p.place.clone(),
            };
            let (r, _) = row(ui, self.t(p.name), &note, true, &extra, |ui| match (p.set, &here) {
                (_, Some(text)) => {
                    let (r, _) = ui.allocate_exact_size(vec2(150.0, 6.0), Sense::hover());
                    work_bar(ui, r, part_of(text));
                }
                (Some(set), None) => {
                    ui.add_enabled_ui(can, |ui| {
                        if button(ui, b_get, marked, 96.0, 34.0).on_hover_text(tip).clicked() {
                            get = Some(set);
                        }
                        if marked && p.state == PartState::Missing && quiet_button(ui, "", b_no, 34.0).clicked() {
                            no = Some(p.name);
                        }
                    });
                }
                (None, None) => {
                    ui.label(RichText::new(there).font(strong()).color(c::MUTED)).on_hover_text(tip);
                    let (d, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                    status_dot(ui, d.center(), c::GOOD);
                }
            });
            if n == 0 {
                self.seen(ui, "parts", r);
            }
        }
        if let Some(name) = no {
            let before = self.s.get("parts_skipped").to_owned();
            let now = if before.is_empty() { name.to_owned() } else { format!("{before},{name}") };
            self.s.set("parts_skipped", now);
            self.note(self.t("part_skipped"), vec![("parts_skipped".to_owned(), before)]);
        }
        if let Some(set) = get {
            if set == deps::Set::Helixsr {
                // Someone else's program, NVIDIA's DLL under NVIDIA's license, a long build: asked first.
                self.ask(self.t("m_helixsr"), Kind::Question, Then::Deps(vec![set]));
            } else {
                self.start_task(Work::Deps(vec![set]));
            }
        }
    }

    pub(super) fn page_tools(&mut self, ui: &mut egui::Ui) {
        let keys = ["b_open", "b_zip", "b_clear", "b_reset", "b_check", "b_export", "b_import", "b_support", "b_discord"];
        let bw = keys.iter().map(|k| text_w(ui, self.t(k), strong()) + 32.0).fold(124.0, f32::max);
        let layer = self.root.layer.clone();
        let mut act = "";
        self.parts_section(ui);

        head(ui, self.t("grp_launcher"), false);
        let newer = matches!(self.check, Check::New(_));
        let note = match &self.check {
            Check::Idle => String::new(),
            Check::Checking(_) => self.t("upd_checking").to_owned(),
            Check::Latest => self.t("upd_latest").to_owned(),
            Check::New(r) => fmt(self.t("upd_banner"), &[&r.version_text()]),
            Check::Failed(e) => fmt(self.t("upd_failed"), &[e]),
            Check::Dev => self.t("upd_dev").to_owned(),
        };
        let label = self.t(if newer { "b_upd_restart" } else { "b_check" });
        let can = !matches!(self.check, Check::Dev | Check::Checking(_)) && self.task.is_none();
        let extra = Extra { new: newer.then(|| self.t("new")), reset: None };
        row(ui, &format!("AURIX RX {}", paths::AURIX_VERSION), &note, true, &extra, |ui| {
            ui.add_enabled_ui(can, |ui| {
                if button(ui, label, newer, bw, 34.0).clicked() {
                    act = "update";
                }
            });
        });
        let extra = Extra { new: self.new_word("ui_language"), reset: None };
        let (title, note) = (self.t("lang"), self.t("lang_tip"));
        let (r, _) = row(ui, title, note, true, &extra, |ui| self.language_picker(ui, "ui_language", 160.0));
        self.seen(ui, "ui_language", r);
        let mut glass = self.s.on("glass");
        card(ui, self.t("glass"), self.t("glass_note"), true, |ui| {
            toggle(ui, &mut glass);
        });
        self.s.set("glass", if glass { "on" } else { "off" });
        if glass {
            self.choice(ui, "glass_see", "glass_see", "glass_see_note");
        }
        let rows = [("t_reset", "t_reset_note", "b_reset", "reset"), ("t_page", "t_page_note", "b_open", "page"), ("t_support", "t_support_note", "b_support", "support"), ("t_discord", "t_discord_note", "b_discord", "discord")];
        for (title, note, label, what) in rows {
            card(ui, self.t(title), self.t(note), true, |ui| {
                if button(ui, self.t(label), false, bw, 34.0).clicked() {
                    act = what;
                }
            });
        }

        head(ui, self.t("grp_files"), false);
        if self.cache_mb.is_none() && let Some(l) = &layer {
            self.cache_mb = Some(paths::folder_mb(&l.home.join("cache")));
        }
        let cache = match self.cache_mb {
            Some(mb) if mb > 0 => format!("{} MB. {}", paths::thousands(mb, self.lang.marks().0), self.t("t_cache_note")),
            _ => self.t("cache_empty").to_owned(),
        };
        // F10's settings as one .ini to share, the same file F10 > Export settings writes.
        let sharing = self.share_rx.is_some();
        let rows = [
            ("t_zip", self.t("t_zip_note"), "b_zip", "zip"),
            ("t_cache", cache.as_str(), "b_clear", "cache"),
            ("t_export", self.t("t_export_note"), "b_export", "export"),
            ("t_import", self.t("t_import_note"), "b_import", "import"),
        ];
        for (title, note, label, what) in rows {
            card(ui, self.t(title), note, true, |ui| {
                let free = !sharing || !matches!(what, "export" | "import");
                if ui.add_enabled_ui(free, |ui| button(ui, self.t(label), false, bw, 34.0)).inner.clicked() {
                    act = what;
                }
            });
        }
        let Some(l) = layer else {
            if matches!(act, "zip" | "cache" | "export" | "import") {
                self.say(self.t("m_no_layer"), Kind::Warning);
                return;
            }
            return self.tools_act(act);
        };
        match act {
            "zip" if services::log_zip(&l).is_none() => self.say(self.t("m_no_zip"), Kind::Warning),
            "cache" if paths::game_running() => self.say(self.t("m_close_game"), Kind::Warning),
            "cache" => {
                let ask = fmt(self.t("m_clear"), &[&paths::folder_mb(&l.home.join("cache")).to_string()]);
                self.ask(ask, Kind::Question, Then::ClearCache(l));
            }
            "export" | "import" => self.start_share(act == "export"),
            _ => self.tools_act(act),
        }
    }

    /// What System's buttons do that needs no game layer in the folder.
    fn tools_act(&mut self, act: &str) {
        match act {
            "reset" => self.ask(self.t("m_reset"), Kind::Question, Then::Reset),
            "page" => match update::repo(&self.root.dir) {
                Some(repo) => paths::open(&format!("https://github.com/{repo}")),
                None => paths::open(&self.root.dir.display().to_string()),
            },
            "update" => self.on_update(),
            // AURIX 0.4.19: the page where a player can support the project, in the browser.
            "support" => paths::open(paths::SUPPORT_URL),
            // AURIX 0.4.31: the community's server.
            "discord" => paths::open(paths::DISCORD_URL),
            _ => {}
        }
    }
}

/// The makers side by side; the one clicked, with its mark (to be downloaded first).
fn maker_seg<'a>(ui: &mut egui::Ui, salt: &str, makers: &[(&'a str, &'a str, &'static str)], now: &str, get_tip: &str) -> Option<(&'a str, &'static str)> {
    let items: Vec<Seg> = makers.iter().map(|&(id, name, mark)| Seg { mark, tip: if mark.is_empty() { String::new() } else { get_tip.to_owned() }, ..Seg::new(name, id == now) }).collect();
    segmented(ui, salt, &items).map(|n| (makers[n].0, makers[n].2))
}

/// A panel cell's bar.
fn track(cell: Rect) -> Rect {
    Rect::from_min_size(pos2(cell.left(), cell.top() + 62.0), vec2(cell.width(), 6.0))
}
