//! What is around the pages: the rail, the title and the settings' tools, the footer (PLAY, its
//! menu, the shaders' bar) and the short notes at the bottom.

use super::widgets::*;
use super::*;

/// What PLAY's menu was asked for: a start, or a page.
#[derive(Clone, Copy)]
enum MenuPick {
    Start(play::Mode),
    /// The shaders prepared here, the game then started or not.
    Prepare(bool),
    Page(usize),
    /// The game closed and opened again.
    Restart,
}

/// PLAY's arrow's width, and its corners' radius.
const PLAY_ARROW: f32 = 40.0;
const PLAY_R: u8 = 14;

impl App {
    /// The red marks of the rail: what each page has new, to download or to update.
    pub(super) fn marks(&self) -> [usize; PAGES.len()] {
        let mut n = [0; PAGES.len()];
        for i in news::fresh(&self.s) {
            if let Some(p) = PAGES.iter().position(|p| p.0 == i.page) {
                n[p] += 1;
            }
        }
        n[P_TOOLS] += self.parts_to_get() + usize::from(matches!(self.check, Check::New(_)));
        n
    }

    /// The rail: the wordmark (AURIX RX, by Pinex), the pages, the version and the language.
    pub(super) fn rail(&mut self, ui: &mut egui::Ui) {
        let rect = ui.max_rect();
        let x = rect.left() + 22.0;
        // The symbol, the name beside it and the stroke under both: the only slanted things.
        let (name, logo) = self.logo(ui, x - 5.0, rect.top() + 39.0, 28.0, false);
        paint_text(ui, pos2(name.right(), logo.bottom() - 9.0), Align2::RIGHT_TOP, "by Pinex", font(12.0, "semibold"), c::SUBTLE);
        // AURIX 0.4.36: a click on it is the way back to the cover.
        let home = ui.interact(name.union(logo), egui::Id::unique("rail_home"), Sense::click_and_drag()).on_hover_text(self.t("cover_home")).on_hover_cursor(egui::CursorIcon::PointingHand);
        if home.drag_started_by(egui::PointerButton::Primary) {
            // (Held, it still moves the window, as the strip over it did.)
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        } else if home.clicked() {
            (self.cover, self.quick, self.page_at) = (true, false, f64::INFINITY);
            ui.ctx().request_repaint();
        }
        // The pages, the settings and the rest under a small title each; on a short window
        // closer together, then without the titles, then over the version.
        let top = logo.bottom() + 20.0;
        let lang_y = rect.bottom() - 10.0 - 34.0;
        let card_top = lang_y - 8.0 - 52.0;
        // AURIX 0.4.19: "Support AURIX" over the version; AURIX 0.4.31: the community's row between the two.
        // AURIX 0.4.33: both are always there. With less room the pages come closer together, then lose their titles,
        // then the two share one row, and last the version's card goes (the System page has it too).
        let community_top = card_top - 8.0 - 40.0;
        let support_top = community_top - 8.0 - 52.0;
        let n_pages = PAGES.len() as f32;
        let group_h = 26.0;
        let fits = |bottom: f32, groups: bool| (bottom - 8.0 - top - if groups { group_h * RAIL_GROUPS.len() as f32 } else { 0.0 }) / n_pages;
        const PAIR: f32 = 34.0;
        let over_card = card_top - 8.0 - PAIR;
        let (links_top, groups, show_card, cards) = [
            (support_top, true, true, true),
            (support_top, false, true, true),
            (over_card, true, true, false),
            (over_card, false, true, false),
        ]
        .into_iter()
        .find(|&(bottom, groups, ..)| fits(bottom, groups) >= 29.0)
        .unwrap_or((lang_y - 8.0 - PAIR, false, false, false));
        let step = fits(links_top, groups).clamp(25.0, 42.0);
        let marks = self.marks();
        let base = ui.scope_id();
        let mut y = top;
        let mut picked_y = y;
        // Where each page's row is, then the picked one's plate (it slides), then the rows.
        let mut rows = Vec::with_capacity(PAGES.len());
        for n in 0..PAGES.len() {
            if groups && let Some((_, g)) = RAIL_GROUPS.iter().find(|(at, _)| *at == n) {
                paint_text(ui, pos2(rect.left() + 24.0, y + group_h - 5.0), Align2::LEFT_BOTTOM, self.t(g), font(12.0, "semibold"), c::SUBTLE);
                y += group_h;
            }
            let r = Rect::from_min_size(pos2(rect.left() + 12.0, y), vec2(rect.width() - 24.0, step - 3.0));
            if n == self.page {
                picked_y = r.top();
            }
            rows.push(r);
            y += step;
        }
        let py = rect.top() + ease(ui, base.with("nav_plate"), picked_y - rect.top(), 0.14);
        let plate = Rect::from_min_size(pos2(rect.left() + 12.0, py), vec2(rect.width() - 24.0, step - 3.0));
        ui.painter().rect_filled(plate, CornerRadius::same(8), c::RAISE);
        // AURIX 0.4.31: a short red mark on the picked page's left, and a hairline round it.
        ui.painter().rect_stroke(plate, CornerRadius::same(8), Stroke::new(1.0, c::LINE_FRAME), egui::StrokeKind::Inside);
        let mark = Rect::from_center_size(pos2(plate.left() + 1.5, plate.center().y), vec2(3.0, (plate.height() * 0.42).min(16.0)));
        ui.painter().rect_filled(mark, CornerRadius::same(2), c::ACCENT);
        for (n, r) in rows.into_iter().enumerate() {
            let (_, key, glyph, _) = PAGES[n];
            let keys = format!("Ctrl+{}", (n + 1) % 10);
            let resp = ui.interact(r, base.with(("nav", n)), Sense::click()).on_hover_text(fmt(self.t("nav_tip"), &[&keys]));
            if resp.clicked() {
                self.go(n);
            }
            let sel = self.page == n;
            let t = fade(ui, resp.id, resp.hovered() && !sel);
            let s = ui.ctx().animate_bool_with_time(resp.id.with("sel"), sel, 0.14);
            ui.painter().rect_filled(r, CornerRadius::same(8), c::HOVER.gamma_multiply(t));
            let ink = mix(c::MUTED, c::TEXT, t.max(s));
            paint_text(ui, pos2(r.left() + 22.0, r.center().y), Align2::CENTER_CENTER, &glyph.to_string(), icon(15.5), mix(mix(c::SUBTLE, c::TEXT, t), c::ACCENT, s));
            paint_text(ui, pos2(r.left() + 43.0, r.center().y), Align2::LEFT_CENTER, self.t(key), font(14.0, "semibold"), ink);
            badge(ui, resp.id.with("badge"), pos2(r.right() - 10.0, r.center().y), marks[n]);
        }
        self.rail_language(ui, Rect::from_min_size(pos2(rect.left() + 12.0, lang_y), vec2(rect.width() - 24.0, 34.0)));
        if show_card {
            self.rail_version(ui, Rect::from_min_size(pos2(rect.left() + 12.0, card_top), vec2(rect.width() - 24.0, 52.0)));
        }
        let (left, wide) = (rect.left() + 12.0, rect.width() - 24.0);
        if cards {
            self.rail_community(ui, Rect::from_min_size(pos2(left, community_top), vec2(wide, 40.0)), false);
            self.rail_support(ui, Rect::from_min_size(pos2(left, support_top), vec2(wide, 52.0)), false);
        } else {
            let first = (wide * 0.55).round();
            self.rail_support(ui, Rect::from_min_size(pos2(left, links_top), vec2(first, PAIR)), true);
            self.rail_community(ui, Rect::from_min_size(pos2(left + first + 6.0, links_top), vec2(wide - first - 6.0, PAIR)), true);
        }
    }

    /// AURIX 0.4.19: "Support AURIX", in AURIX's red over the version, opening the support page
    /// in the browser. `brief`: its sign and one word, where the two links share a row.
    fn rail_support(&mut self, ui: &mut egui::Ui, card: Rect, brief: bool) {
        let resp = ui.interact(card, egui::Id::unique("rail_support"), Sense::click()).on_hover_text(self.t("t_support_note")).on_hover_cursor(egui::CursorIcon::PointingHand);
        let t = fade(ui, resp.id, resp.hovered());
        let fill = if resp.is_pointer_button_down_on() { c::ACCENT_DOWN } else { mix(c::ACCENT, c::ACCENT_HOVER, t) };
        ui.painter().rect_filled(card, CornerRadius::same(8), fill);
        if resp.clicked() {
            paths::open(paths::SUPPORT_URL);
        }
        if brief {
            return link_word(ui, card, "\u{EB52}", self.t("b_support"), c::ACCENT_FG);
        }
        paint_text(ui, pos2(card.left() + 22.0, card.center().y), Align2::CENTER_CENTER, "\u{EB52}", icon(15.0), c::ACCENT_FG);
        let (tx, room) = (card.left() + 43.0, card.width() - 43.0 - 10.0);
        paint_cut(ui, pos2(tx, card.top() + 8.0), self.t("support_card"), strong(), c::ACCENT_FG, room);
        paint_cut(ui, pos2(tx, card.top() + 28.0), self.t("support_card_sub"), small(), c::ACCENT_FG.gamma_multiply(0.85), room);
    }

    /// The language, at the rail's bottom.
    fn rail_language(&mut self, ui: &mut egui::Ui, r: Rect) {
        paint_text(ui, pos2(r.left() + 22.0, r.center().y), Align2::CENTER_CENTER, "\u{E774}", icon(15.0), c::SUBTLE);
        let inner = Rect::from_min_max(pos2(r.left() + 40.0, r.top()), r.max);
        ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| self.language_picker(ui, "rail_language", inner.width() - 18.0)).response.on_hover_text(self.t("lang_tip"));
    }

    /// The launcher's language, in each one's own name.
    pub(super) fn language_picker(&mut self, ui: &mut egui::Ui, id: &str, width: f32) {
        let values: Vec<String> = Lang::ALL.iter().map(|l| l.code().to_owned()).collect();
        let names: Vec<String> = Lang::ALL.iter().map(|l| l.name().to_owned()).collect();
        let mut value = self.lang.code().to_owned();
        let ask = id != "ui_language" && std::mem::take(&mut self.lang_ask);
        let (changed, open) = picker_open(ui, id, &values, &names, &mut value, width, ask);
        // The names in the list need the Asian letters, while it is open.
        self.lang_open |= open;
        if changed && let Some(l) = Lang::of_code(&value) {
            self.s.set("ui_language", value);
            self.lang = l;
            self.lang_arg = None;
        }
    }

    /// The version, and what the last look for a newer one found.
    pub(super) fn rail_version(&mut self, ui: &mut egui::Ui, card: Rect) {
        let newer = matches!(self.check, Check::New(_));
        let tip = if newer { self.t("ver_tip_new") } else { self.t("ver_tip") };
        let resp = ui.interact(card, ui.scope_id().with("version"), Sense::click()).on_hover_text(tip).on_hover_cursor(egui::CursorIcon::PointingHand);
        let t = fade(ui, resp.id, resp.hovered());
        ui.painter().rect_filled(card, CornerRadius::same(8), mix(c::HOVER, c::RAISE, t));
        let (light, line, ink) = match &self.check {
            Check::New(r) => (c::ACCENT, fmt(self.t("upd_banner"), &[&r.version_text()]), c::TEXT),
            Check::Checking(_) => (c::SUBTLE, self.t("upd_checking").to_owned(), c::NOTE),
            Check::Latest => (c::GOOD, self.t("upd_latest").to_owned(), c::NOTE),
            _ => (c::SUBTLE, self.t("ver_tip").to_owned(), c::NOTE),
        };
        status_dot(ui, pos2(card.left() + 22.0, card.center().y), light);
        let (tx, room) = (card.left() + 43.0, card.width() - 43.0 - 10.0);
        paint_cut(ui, pos2(tx, card.top() + 8.0), &format!("AURIX RX {}", paths::AURIX_VERSION), strong(), c::TEXT, room);
        paint_cut(ui, pos2(tx, card.top() + 28.0), &line, small(), ink, room);
        if resp.clicked() {
            if newer {
                self.upd_open = true;
            } else {
                self.go(P_TOOLS);
            }
        }
    }

    /// The page's title and the line under it, and on the settings their tools: a search, the
    /// changed ones only, this page's back to the defaults.
    pub(super) fn page_head(&mut self, ui: &mut egui::Ui) {
        if self.page == 0 {
            self.hero(ui);
            return;
        }
        let (id, key, _, meta) = PAGES[self.page];
        if self.filtering() {
            ui.label(RichText::new(self.t("find_title")).font(head_font(26.0)).color(c::TEXT));
        } else {
            ui.label(RichText::new(self.t(key)).font(head_font(26.0)).color(c::TEXT));
        }
        ui.add(egui::Label::new(RichText::new(self.t(if self.filtering() { "find_meta" } else { meta })).font(body()).color(c::MUTED)).wrap());
        ui.add_space(14.0);
        if !(P_SETTINGS.0..=P_SETTINGS.1).contains(&self.page) {
            return;
        }
        let changed = self.changed_keys(None).len();
        let here = self.changed_keys(Some(id));
        let (word, reset) = (self.t("find_changed"), self.t("find_reset"));
        let mut back = false;
        ui.horizontal(|ui| {
            let bw = text_w(ui, word, strong()) + 60.0;
            let rw = text_w(ui, reset, strong()) + 50.0;
            let hint = RichText::new(self.t("find_hint")).color(c::SUBTLE);
            let field = egui::TextEdit::singleline(&mut self.find).id(egui::Id::unique("find")).hint_text(hint).font(body()).align(Align2::LEFT_CENTER).margin(egui::Margin { left: 36, right: 34, top: 8, bottom: 8 });
            let r = ui.add_sized(vec2((ui.available_width() - bw - rw - 20.0).max(160.0), 36.0), field);
            paint_text(ui, pos2(r.rect.left() + 18.0, r.rect.center().y), Align2::CENTER_CENTER, "\u{E721}", icon(13.0), c::SUBTLE);
            if self.find.is_empty() {
                let k = Rect::from_center_size(pos2(r.rect.right() - 18.0, r.rect.center().y), vec2(18.0, 20.0));
                ui.painter().rect_filled(k, CornerRadius::same(4), c::RAISE);
                paint_text(ui, k.center(), Align2::CENTER_CENTER, "/", small(), c::MUTED);
            } else {
                let k = Rect::from_center_size(pos2(r.rect.right() - 18.0, r.rect.center().y), vec2(24.0, 24.0));
                // A child of its own, so that what follows in the line does not move for it.
                if icon_button(&mut ui.new_child(egui::UiBuilder::new().max_rect(k)), "\u{E711}", 24.0).clicked() {
                    self.find.clear();
                }
            }
            // "Changed", lit while only those are shown.
            let (b, resp) = ui.allocate_exact_size(vec2(bw, 36.0), Sense::click());
            let t = fade(ui, resp.id, resp.hovered());
            let on = self.find_changed;
            ui.painter().rect_filled(b, CornerRadius::same(8), if on { c::RAISE_HI } else { mix(c::WELL, c::RAISE, t) });
            let tr = paint_text(ui, pos2(b.left() + 14.0, b.center().y), Align2::LEFT_CENTER, word, strong(), if on { c::TEXT } else { mix(c::MUTED, c::TEXT, t) });
            paint_text(ui, pos2((tr.right() + 8.0).max(b.right() - 14.0), b.center().y), Align2::RIGHT_CENTER, &changed.to_string(), head_font(13.0), c::TEXT);
            if resp.on_hover_text(self.t("find_changed_tip")).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                self.find_changed = !on;
            }
            ui.add_enabled_ui(!here.is_empty() && !self.filtering(), |ui| back = quiet_button(ui, "\u{E7A7}", reset, 36.0).on_hover_text(self.t("find_reset_tip")).clicked());
        });
        ui.add_space(14.0);
        if back {
            let undo = here.iter().map(|k| ((*k).to_owned(), self.s.get(k).to_owned())).collect();
            for k in &here {
                self.s.set(k, crate::settings::default_of(k));
            }
            self.note(fmt(self.t("find_reset_done"), &[&here.len().to_string()]), undo);
        }
    }

    /// Whether all is ready to play, and its light.
    pub(super) fn state(&self) -> (Color32, &'static str) {
        if self.prep.is_some() {
            (c::ACCENT, self.t("prep_title"))
        } else if self.game_was_running {
            (c::ACCENT, self.t("hero_running"))
        } else if self.ok() {
            (c::GOOD, self.t("ready"))
        } else {
            (c::WARN, self.t("missing"))
        }
    }

    /// The Play page's top: this PC's card, its memory and screen, and whether all is ready.
    fn hero(&mut self, ui: &mut egui::Ui) {
        let w = ui.available_width();
        let (r, _) = ui.allocate_exact_size(vec2(w, 156.0), Sense::hover());
        ui.painter().rect_filled(r, CornerRadius::same(14), Color32::from_rgb(26, 17, 21));
        // The slants, as the wordmark leans; they slide into their place once.
        let t = self.entered(ui, 0.45);
        let p = ui.painter().with_clip_rect(r.shrink(1.0));
        let lean = 58.0;
        for (i, (wide, a)) in [(46.0f32, 0.95f32), (26.0, 0.6), (64.0, 0.34), (18.0, 0.22), (40.0, 0.12)].iter().enumerate() {
            let x = r.right() - 64.0 - i as f32 * 62.0 - (1.0 - t) * (26.0 + 16.0 * i as f32);
            let (top, low) = (c::ACCENT.gamma_multiply(a * t), c::ACCENT.gamma_multiply(a * t * 0.08));
            let mut m = egui::Mesh::default();
            m.colored_vertex(pos2(x - wide, r.top()), top);
            m.colored_vertex(pos2(x, r.top()), top);
            m.colored_vertex(pos2(x - lean, r.bottom()), low);
            m.colored_vertex(pos2(x - lean - wide, r.bottom()), low);
            m.add_triangle(0, 1, 2);
            m.add_triangle(0, 2, 3);
            p.add(m);
        }
        let x = r.left() + 26.0;
        let room = w * 0.62;
        let (name, specs) = match &self.hw {
            Some(h) => (
                gpu_short(&h.gpu),
                format!("{:.0} GB VRAM  ·  {:.0} GB RAM  ·  {} × {}, {} Hz", h.vram_gb, h.ram_gb, h.screen_w, h.screen_h, h.hz),
            ),
            None => ("AURIX RX".to_owned(), self.t("reco_wait").to_owned()),
        };
        let name = paint_cut(ui, pos2(x, r.top() + 24.0), &name, head_font(29.0), c::WHITE, room);
        let specs = paint_cut(ui, pos2(x, r.top() + 66.0), &specs, body(), Color32::from_rgb(190, 178, 182), room);
        let (light, state) = self.state();
        let at = pos2(x + 5.0, r.bottom() - 30.0);
        status_dot(ui, at, light);
        let s = paint_text(ui, at + vec2(15.0, 0.0), Align2::LEFT_CENTER, state, strong(), c::TEXT);
        let mut end = name.right().max(specs.right()).max(s.right());
        if let Some(l) = perf::Last::from_text(self.s.get("perf_last")).filter(|_| !self.game_was_running && self.prep.is_none()) {
            let line = fmt(self.t("hero_last"), &[&self.ago(l.stamp as i64)]);
            end = end.max(paint_text(ui, pos2(s.right() + 18.0, at.y), Align2::LEFT_CENTER, &line, body(), Color32::from_rgb(160, 148, 152)).right());
        }
        self.pad_hint(ui, r, end);
        ui.add_space(18.0);
    }

    /// The footer: the state on the left, "close on play" and PLAY on the right; the shaders'
    /// bar over the whole of it while they are prepared.
    pub(super) fn footer(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let rect = ui.max_rect();
        ui.painter().hline(rect.x_range(), rect.top() + 0.5, Stroke::new(1.0, c::LINE_FRAME));
        if self.prep.is_some() {
            self.prep_footer(ui, rect);
            return;
        }
        // PLAY, bottom right (AURIX 0.4.36: STOP in its place while the game runs).
        let play_w = self.play_width(ui);
        let play_rect = self.play_button(ui, ctx, pos2(rect.right() - 20.0 - play_w, rect.center().y - 23.0), 46.0, true);
        // The state, bottom left.
        let state = self.state_chip(ui, pos2(rect.left() + 12.0, rect.center().y));
        // "Close on play", left of PLAY; dropped when the window is too narrow for it.
        let cap = self.t("close_on_play");
        let toggle_w = 42.0 + 10.0 + text_w(ui, cap, body());
        let tx = play_rect.left() - 24.0 - toggle_w;
        if tx >= state.right() + 24.0 {
            let mut close = self.s.on("close_on_play");
            let tr = Rect::from_min_size(pos2(tx, rect.center().y - 16.0), vec2(toggle_w, 32.0));
            let resp = ui.interact(tr, ui.scope_id().with("close_on_play"), Sense::click());
            if resp.clicked() {
                close = !close;
            }
            let sw = Rect::from_min_size(pos2(tr.left(), tr.center().y - 12.0), vec2(42.0, 24.0));
            switch_track(ui, resp.id, sw, close, true, resp.hovered());
            paint_text(ui, pos2(sw.right() + 10.0, tr.center().y), Align2::LEFT_CENTER, cap, body(), if resp.hovered() { c::TEXT } else { c::MUTED });
            self.s.set("close_on_play", if close { "on" } else { "off" });
            // AURIX 0.4.34: "Skip the intro" beside it, where it is seen before PLAY (it stays on the
            // Game page too, and the pad reaches it there); dropped first when the window is narrow.
            let cap = self.t("skip_intro");
            let w = 42.0 + 10.0 + text_w(ui, cap, body());
            let ix = tx - 24.0 - w;
            if ix >= state.right() + 24.0 {
                let mut skip = self.s.on("skip_intro");
                let ir = Rect::from_min_size(pos2(ix, rect.center().y - 16.0), vec2(w, 32.0));
                let resp = ui.interact(ir, ui.scope_id().with("skip_intro_footer"), Sense::click());
                let hovered = resp.hovered();
                if resp.on_hover_text(self.t("skip_intro_note")).clicked() {
                    skip = !skip;
                }
                let sw = Rect::from_min_size(pos2(ir.left(), ir.center().y - 12.0), vec2(42.0, 24.0));
                switch_track(ui, ui.scope_id().with("skip_intro_footer"), sw, skip, true, hovered);
                paint_text(ui, pos2(sw.right() + 10.0, ir.center().y), Align2::LEFT_CENTER, cap, body(), if hovered { c::TEXT } else { c::MUTED });
                self.s.set("skip_intro", if skip { "on" } else { "off" });
            }
        }
    }

    /// The state's light and words from `at` (the middle of its left end) on: a click on "something is missing" opens
    /// what. Where it is.
    pub(super) fn state_chip(&mut self, ui: &mut egui::Ui, at: egui::Pos2) -> Rect {
        let ok = self.ok();
        let label = if self.game_was_running { self.t("hero_running") } else if ok { self.t("ready") } else { self.t("missing") };
        let state = Rect::from_min_size(pos2(at.x, at.y - 20.0), vec2(text_w(ui, label, strong()) + 52.0, 40.0));
        let resp = ui.interact(state, ui.scope_id().with("state"), if ok { Sense::hover() } else { Sense::click() });
        if !ok {
            let t = fade(ui, resp.id, resp.hovered());
            ui.painter().rect_filled(state, CornerRadius::same(8), c::RAISE.gamma_multiply(t));
        }
        status_dot(ui, pos2(state.left() + 22.0, state.center().y), if self.game_was_running { c::ACCENT } else if ok { c::GOOD } else { c::WARN });
        let ink = if self.cover || !ok { c::TEXT } else { c::MUTED };
        paint_text(ui, pos2(state.left() + 43.0, state.center().y), Align2::LEFT_CENTER, label, strong(), ink);
        if !ok && resp.on_hover_text(self.t("missing_tip")).clicked() {
            self.go(if self.game_state() == GameExe::Ok { P_TOOLS } else { 0 });
        }
        state
    }

    /// How wide PLAY is: the same with each of its words, so that nothing beside it moves.
    fn play_width(&self, ui: &egui::Ui) -> f32 {
        ["play", "stop", "stopping"].map(|k| text_w(ui, self.t(k), cond(16.0)) + 76.0).into_iter().fold(176.0, f32::max) + PLAY_ARROW
    }

    /// PLAY, its top left at `at`, in two parts: the start and, on its right, an arrow that opens the other ways to
    /// start, over it (`up`) or under it. AURIX 0.4.36: while the game runs the same button closes it (it was one of
    /// three in a row), and its arrow has "start again". Where it is.
    pub(super) fn play_button(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, at: egui::Pos2, h: f32, up: bool) -> Rect {
        let play_w = self.play_width(ui);
        let main_w = play_w - PLAY_ARROW;
        let play_rect = Rect::from_min_size(at, vec2(play_w, h));
        let busy = self.stopping.is_some();
        let running = self.game_was_running || busy;
        let enabled = if running { !busy } else { self.root.layer.is_some() && self.task.is_none() && self.prep.is_none() };
        let label = self.t(if busy { "stopping" } else if running { "stop" } else { "play" });
        #[cfg(test)]
        {
            self.play_at = play_rect;
        }
        let mut clicked = false;
        let mut menu_pick: Option<MenuPick> = None;
        let shader_lines = if running { Vec::new() } else { self.shader_lines() };
        let menu: Vec<(&str, &str, &str, MenuPick)> = if running {
            vec![
                ("\u{E72C}", self.t("pm_restart"), self.t("restart_tip"), MenuPick::Restart),
                ("\u{E713}", self.t("pm_options"), self.t("pm_options_note"), MenuPick::Page(P_ADVANCED)),
            ]
        } else {
            vec![
                ("\u{E768}", self.t("pm_now"), self.t("pm_now_note"), MenuPick::Start(play::Mode::Now)),
                ("\u{E9F5}", self.t("pm_prepared"), self.t("pm_prepared_note"), MenuPick::Prepare(true)),
                ("\u{E896}", self.t("pm_only"), self.t("pm_only_note"), MenuPick::Prepare(false)),
                ("\u{E713}", self.t("pm_options"), self.t("pm_options_note"), MenuPick::Page(P_ADVANCED)),
                ("\u{EA86}", self.t("pm_mods"), self.t("pm_mods_note"), MenuPick::Page(P_MODS)),
            ]
        };
        let more_tip = self.t("play_more_tip");
        let play_tip = self.t(if running { "stop_tip" } else { "play_tip" });
        let mut menu_opened = false;
        let force_open = std::mem::take(&mut self.menu_ask);
        ui.scope_builder(egui::UiBuilder::new().max_rect(play_rect), |ui| {
            ui.add_enabled_ui(enabled, |ui| {
                let (whole, _) = ui.allocate_exact_size(vec2(play_w, h), Sense::hover());
                let r = Rect::from_min_size(whole.min, vec2(main_w, h));
                let arrow = Rect::from_min_max(pos2(r.right(), whole.top()), whole.max);
                let resp = ui.interact(r, ui.scope_id().with("play_main"), Sense::click());
                let arrow_resp = ui.interact(arrow, ui.scope_id().with("play_more"), Sense::click()).on_hover_text(more_tip).on_hover_cursor(egui::CursorIcon::PointingHand);
                let on = ui.is_enabled();
                let t = fade(ui, resp.id, resp.hovered() && on);
                let ta = fade(ui, arrow_resp.id, arrow_resp.hovered() && on);
                // Red to play, light while it closes the game: one look tells which of the two it is.
                let turned = ui.ctx().animate_bool_with_time(resp.id.with("running"), running, 0.14);
                let fill = |resp: &egui::Response, t: f32| {
                    let down = resp.is_pointer_button_down_on();
                    let play = if !on { c::RAISE } else if down { c::ACCENT_DOWN } else { mix(c::ACCENT, c::ACCENT_HOVER, t) };
                    let stop = if !on { c::MUTED } else if down { Color32::from_rgb(208, 208, 214) } else { mix(c::TEXT, c::WHITE, t) };
                    mix(play, stop, turned)
                };
                if on && t > 0.0 && !running {
                    // A light under it while the pointer is on it.
                    let glow = egui::Shadow { offset: [0, 3], blur: 22, spread: 0, color: c::ACCENT.gamma_multiply(0.45 * t) };
                    ui.painter().add(glow.as_shape(whole, CornerRadius::same(PLAY_R)));
                }
                ui.painter().rect_filled(r, CornerRadius { nw: PLAY_R, sw: PLAY_R, ne: 0, se: 0 }, fill(&resp, t));
                ui.painter().rect_filled(arrow, CornerRadius { nw: 0, sw: 0, ne: PLAY_R, se: PLAY_R }, fill(&arrow_resp, ta));
                let seam = if running { Color32::from_rgb(176, 176, 184) } else if on { c::ACCENT_DOWN } else { c::LINE };
                ui.painter().vline(arrow.left(), arrow.y_range().shrink(10.0), Stroke::new(1.0, seam));
                let ink = if running { c::FRAME } else if on { c::ACCENT_FG } else { c::SUBTLE };
                paint_text(ui, arrow.center(), Align2::CENTER_CENTER, if up { "\u{E70E}" } else { "\u{E70D}" }, icon(11.0), ink);
                if resp.has_focus() {
                    ui.painter().rect_stroke(r.shrink(3.0), CornerRadius::same(PLAY_R - 3), Stroke::new(1.5, ink), StrokeKind::Inside);
                }
                let mut popup = egui::Popup::menu(&arrow_resp).anchor(egui::PopupAnchor::ParentRect(whole)).align(if up { egui::RectAlign::TOP_END } else { egui::RectAlign::BOTTOM_START }).gap(8.0).width(372.0);
                if force_open {
                    popup = popup.open_memory(Some(egui::SetOpenCommand::Bool(true)));
                }
                let shown = popup.show(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for (n, (glyph, title, note, pick)) in menu.iter().enumerate() {
                        if menu_row(ui, glyph, title, note).clicked() {
                            menu_pick = Some(*pick);
                        }
                        if n == 2 {
                            ui.add_space(4.0);
                            ui.separator();
                            ui.add_space(4.0);
                        }
                    }
                    if shader_lines.is_empty() {
                        return;
                    }
                    ui.add_space(4.0);
                    ui.separator();
                    egui::Frame::new().inner_margin(egui::Margin { left: 12, right: 10, top: 6, bottom: 8 }).show(ui, |ui| {
                        ui.with_layout(Layout::top_down(Align::Min), |ui| {
                            for (line, color) in &shader_lines {
                                ui.add(egui::Label::new(RichText::new(line).font(small()).color(*color)).wrap());
                            }
                        });
                    });
                });
                menu_opened = shown.is_some();
                let tw = text_w(ui, label, cond(16.0));
                let left = r.center().x - (12.0 + 11.0 + tw) / 2.0;
                let cy = r.center().y;
                if running {
                    // A square, the stop sign.
                    ui.painter().rect_filled(Rect::from_min_size(pos2(left, cy - 6.0), vec2(12.0, 12.0)), CornerRadius::same(3), if busy { c::SUBTLE } else { c::ACCENT });
                } else {
                    let tall = 12.0 * 0.6;
                    ui.painter().add(egui::Shape::convex_polygon(vec![pos2(left, cy - tall), pos2(left + 12.0, cy), pos2(left, cy + tall)], ink, Stroke::NONE));
                }
                paint_text(ui, pos2(left + 23.0, cy), Align2::LEFT_CENTER, label, cond(16.0), ink);
                clicked = resp.on_hover_text(play_tip).on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
            });
        });
        if menu_opened && self.shaders.is_none() {
            self.read_shaders();
        }
        if clicked && running {
            self.stop_game();
        } else if clicked {
            self.play_as(ctx, play::Mode::Usual);
        }
        match menu_pick {
            Some(MenuPick::Start(m)) => self.play_as(ctx, m),
            Some(MenuPick::Prepare(then_play)) => self.prepare(ctx, then_play),
            Some(MenuPick::Page(p)) => self.go(p),
            Some(MenuPick::Restart) => self.restart_game(),
            None => {}
        }
        play_rect
    }

    /// How far the preparation is, in words: what is made of how many, and the time left.
    pub(super) fn prep_words(&self, run: &crate::prepare::Run) -> String {
        use crate::prepare::Phase;
        let (st, sep) = (run.state, self.lang.marks().0);
        match st.phase {
            Phase::Starting => self.t("prep_starting").to_owned(),
            Phase::Saving | Phase::Done | Phase::Stopped => self.t("prep_saving").to_owned(),
            Phase::Making => {
                let count = fmt(self.t("prep_count"), &[&paths::thousands(st.made, sep), &paths::thousands(st.of, sep)]);
                match run.left_s() {
                    Some(s) if s >= 60 => format!("{count}  ·  {}", fmt(self.t("prep_left_min"), &[&s.div_ceil(60).to_string()])),
                    Some(_) => format!("{count}  ·  {}", self.t("prep_left_less")),
                    None => count,
                }
            }
        }
    }

    /// The footer while the shaders are prepared: what is made, the bar, the time left, Cancel.
    pub(super) fn prep_footer(&mut self, ui: &mut egui::Ui, rect: Rect) {
        use crate::prepare::Phase;
        let Some(run) = &self.prep else { return };
        let (st, stopping, then_play) = (run.state, run.stopping(), run.then_play);
        let part = run.part();
        let cancel = self.t("prep_cancel");
        let bw = (text_w(ui, cancel, strong()) + 32.0).max(120.0);
        let mut stop = false;
        let br = Rect::from_min_size(pos2(rect.right() - 20.0 - bw, rect.center().y - 20.0), vec2(bw, 40.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(br), |ui| {
            ui.add_enabled_ui(!stopping && st.phase != Phase::Saving, |ui| stop = button(ui, cancel, false, bw, 40.0).clicked());
        });
        let (x0, x1) = (rect.left() + 34.0, br.left() - 26.0);
        let title = if stopping {
            self.t("prep_stopping").to_owned()
        } else if then_play {
            self.t("prep_title_play").to_owned()
        } else {
            self.t("prep_title").to_owned()
        };
        paint_text(ui, pos2(x0, rect.top() + 11.0), Align2::LEFT_TOP, &title, strong(), c::TEXT);
        let t = ease(ui, egui::Id::unique("prep_bar"), part, 0.3);
        if st.phase == Phase::Making && st.of > 0 {
            paint_text(ui, pos2(x1, rect.top() + 11.0), Align2::RIGHT_TOP, &format!("{:.0}%", (t * 100.0).floor()), head_font(13.5), c::TEXT);
        }
        let track = Rect::from_min_max(pos2(x0, rect.top() + 35.0), pos2(x1, rect.top() + 41.0));
        if matches!(st.phase, Phase::Starting | Phase::Saving) {
            work_bar(ui, track, None);
        } else {
            bar(ui, track, 0.0, t, c::ACCENT);
        }
        let line = self.prep_words(run);
        paint_cut(ui, pos2(x0, rect.top() + 47.0), &line, small(), c::MUTED, x1 - x0);
        if stop && let Some(run) = &mut self.prep {
            run.stop();
        }
    }

    /// A short note at the bottom for some seconds; `undo`: choices its button puts back.
    pub(super) fn note(&mut self, text: impl Into<String>, undo: Vec<(String, String)>) {
        self.toast = Some(Toast { text: text.into(), undo, at: std::time::Instant::now() });
    }

    pub(super) fn show_toast(&mut self, ctx: &egui::Context) {
        const STAYS_S: f32 = 5.0;
        let Some(toast) = &self.toast else { return };
        let age = toast.at.elapsed().as_secs_f32();
        if age >= STAYS_S {
            self.toast = None;
            return;
        }
        let a = (age / 0.16).min((STAYS_S - age) / 0.3).clamp(0.0, 1.0);
        let (text, undoes, label) = (toast.text.clone(), !toast.undo.is_empty(), self.t("fit_undo"));
        // (Over the line of buttons in the version for a pad.)
        let at = if self.pad_version() { vec2(0.0, -72.0) } else { vec2(RAIL_W / 2.0, -(FOOTER_H + 18.0)) };
        let mut undo = false;
        egui::Area::new(egui::Id::unique("toast")).order(egui::Order::Foreground).anchor(Align2::CENTER_BOTTOM, at + vec2(0.0, 10.0 * (1.0 - a))).show(ctx, |ui| {
            ui.set_opacity(a);
            let frame = egui::Frame::new().fill(c::RAISE_HI).corner_radius(CornerRadius::same(10)).inner_margin(egui::Margin::symmetric(16, 8)).shadow(egui::Shadow { offset: [0, 6], blur: 24, spread: 0, color: Color32::from_black_alpha(120) });
            frame.show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_min_height(28.0);
                    ui.add(egui::Label::new(RichText::new(text).font(body()).color(c::TEXT)).extend());
                    if undoes {
                        ui.add_space(8.0);
                        undo = quiet_button(ui, "\u{E7A7}", label, 28.0).clicked();
                    }
                });
            });
        });
        if undo && let Some(t) = self.toast.take() {
            for (k, v) in t.undo {
                self.s.set(&k, v);
            }
        }
        // Only while it moves: in, then out.
        let wait = if age < 0.2 || age > STAYS_S - 0.35 { 16 } else { ((STAYS_S - 0.3 - age) * 1000.0).max(16.0) as u64 };
        ctx.request_repaint_after(std::time::Duration::from_millis(wait));
    }
}

/// A card's name without its maker's words: "Radeon RX 5700 XT".
pub fn gpu_short(gpu: &str) -> String {
    gpu.trim_start_matches("AMD ").trim_start_matches("NVIDIA ").trim_end_matches(" Graphics").replace("(TM)", "").trim().to_owned()
}

/// A link's sign and word in the middle of its button, cut to its room.
pub(super) fn link_word(ui: &mut egui::Ui, r: Rect, sign: &str, word: &str, ink: Color32) {
    let f = font(12.5, "semibold");
    let w = text_w(ui, word, f.clone()).min(r.width() - 31.0);
    let left = r.center().x - (w + 19.0) / 2.0;
    paint_text(ui, pos2(left + 6.5, r.center().y), Align2::CENTER_CENTER, sign, icon(12.5), ink);
    paint_cut(ui, pos2(left + 19.0, r.center().y - 8.5), word, f, ink, w + 1.0);
}
