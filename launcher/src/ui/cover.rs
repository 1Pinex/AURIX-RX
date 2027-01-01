//! AURIX 0.4.36: the cover: what the window opens on after the opening card, before any setting. The name over its
//! stroke, PLAY (which is STOP while the game runs), the few choices changed most, the last session, and the way to
//! the pages, which stay as they are. All of it is painted shapes: nothing is loaded, and nothing is drawn again
//! while nothing changes.

use super::chrome::{SYMBOL, SYMBOL_BOX};
use super::widgets::*;
use super::*;
use eframe::egui::{Mesh, Painter, Pos2};

/// The cover's dark, also what the hills in front are made of.
const DARK: Color32 = Color32::from_rgb(22, 10, 13);
/// The words over it, and the quieter ones.
const WARM: Color32 = Color32::from_rgb(214, 201, 204);
const WARM_LOW: Color32 = Color32::from_rgb(179, 165, 169);

/// The picture's own measure: it fills the window, held to the right.
const ART: [f32; 2] = [1080.0, 740.0];
const SUN: ([f32; 2], f32) = ([760.0, 380.0], 292.0);
const FAR: [[f32; 2]; 11] = [
    [440.0, 560.0], [510.0, 498.0], [558.0, 532.0], [624.0, 462.0], [684.0, 524.0], [736.0, 484.0], [810.0, 550.0], [872.0, 496.0], [930.0, 546.0], [1000.0, 486.0], [1090.0, 566.0],
];
const NEAR: [[f32; 2]; 8] = [[380.0, 640.0], [490.0, 586.0], [580.0, 620.0], [676.0, 576.0], [788.0, 626.0], [872.0, 594.0], [972.0, 634.0], [1100.0, 588.0]];

/// The height of the hills `line` at `x`.
fn hill(line: &[[f32; 2]], x: f32) -> f32 {
    let n = line.windows(2).position(|w| x <= w[1][0]).unwrap_or(line.len() - 2);
    let ([ax, ay], [bx, by]) = (line[n], line[n + 1]);
    ay + (by - ay) * ((x - ax) / (bx - ax)).clamp(0.0, 1.0)
}

/// Rows of points joined into one shape, each row as long as the first.
fn sheet(p: &Painter, rows: &[Vec<(Pos2, Color32)>]) {
    let mut m = Mesh::default();
    for row in rows {
        for (at, ink) in row {
            m.colored_vertex(*at, *ink);
        }
    }
    let w = rows.first().map_or(0, Vec::len) as u32;
    for r in 1..rows.len() as u32 {
        for n in 1..w {
            let (a, b) = ((r - 1) * w + n - 1, r * w + n - 1);
            m.add_triangle(a, a + 1, b);
            m.add_triangle(a + 1, b + 1, b);
        }
    }
    p.add(m);
}

/// The picture over the whole of `s`.
fn art(p: &Painter, s: Rect) {
    let k = (s.width() / ART[0]).max(s.height() / ART[1]);
    let at = |x: f32, y: f32| pos2(s.right() - (ART[0] - x) * k, s.center().y + (y - ART[1] / 2.0) * k);
    // Half a point, in the picture's measure: what the edges fade over.
    let soft = 0.6 / k;
    p.rect_filled(s, CornerRadius::ZERO, DARK);
    for (top, low, wide, a) in [(470.0, 210.0, 70.0, 0.10), (620.0, 360.0, 34.0, 0.16), (1010.0, 750.0, 90.0, 0.13), (1150.0, 890.0, 40.0, 0.22)] {
        p.add(egui::Shape::convex_polygon(vec![at(top, -2.0), at(top + wide, -2.0), at(low + wide, 742.0), at(low, 742.0)], c::ACCENT.gamma_multiply(a), Stroke::NONE));
    }
    // The sun, lighter at its top.
    let ([sx, sy], sr) = SUN;
    let red = |y: f32| Color32::from_rgb(255, 51, 71).lerp_to_gamma(Color32::from_rgb(165, 13, 31), ((y - sy + sr) / (2.0 * sr)).clamp(0.0, 1.0));
    let ring: Vec<_> = (0..=160)
        .map(|n| {
            let (sin, cos) = (std::f32::consts::TAU * n as f32 / 160.0).sin_cos();
            let y = sy + sr * sin;
            vec![(at(sx, sy), red(sy)), (at(sx + (sr - soft) * cos, sy + (sr - soft) * sin), red(y)), (at(sx + (sr + soft) * cos, sy + (sr + soft) * sin), Color32::TRANSPARENT)]
        })
        .collect();
    sheet(p, &ring);
    // Its slants, cut to it.
    let half = |d: f32| (sr * sr - d * d).max(0.0).sqrt();
    for (top, wide) in [(880.0, 70.0), (1000.0, 28.0)] {
        let ink = Color32::from_rgb(125, 8, 22).gamma_multiply(0.55);
        let rows: Vec<_> = (0..=96)
            .map(|n| {
                let y = sy - sr + 2.0 * sr * n as f32 / 96.0;
                let (l, r) = (sx - half(y - sy), sx + half(y - sy));
                let x = top - (y - 60.0) * 260.0 / 660.0;
                let (a, b) = (x.clamp(l, r), (x + wide).clamp(l, r));
                vec![(at(a - soft, y), Color32::TRANSPARENT), (at((a + soft).min(b), y), ink), (at((b - soft).max(a), y), ink), (at(b + soft, y), Color32::TRANSPARENT)]
            })
            .collect();
        sheet(p, &rows);
    }
    // The hills: the far ones only against the sun, the near ones the dark itself.
    let far: Vec<_> = (0..=146)
        .map(|n| {
            let x = sx - sr + 2.0 * sr * n as f32 / 146.0;
            let low = sy + half(x - sx);
            let top = hill(&FAR, x).max(sy - half(x - sx)).min(low);
            let ink = Color32::from_rgb(58, 7, 16);
            vec![(at(x, top - soft), Color32::TRANSPARENT), (at(x, top + soft), ink), (at(x, low), ink), (at(x, low + soft), Color32::TRANSPARENT)]
        })
        .collect();
    sheet(p, &far);
    // (Its corners among them, so that none is cut.)
    let mut xs: Vec<f32> = NEAR.iter().map(|q| q[0]).collect();
    xs.push(NEAR[NEAR.len() - 1][0] + 200.0);
    let near: Vec<_> = xs
        .into_iter()
        .map(|x| {
            let top = hill(&NEAR, x);
            vec![(at(x, top - soft), Color32::TRANSPARENT), (at(x, top + soft), DARK), (at(x, ART[1] + 400.0), DARK)]
        })
        .collect();
    sheet(p, &near);
    // The symbol, as shapes: as large as the window makes it, its edges stay sharp.
    let u = 456.0 / SYMBOL_BOX[2];
    let place = |[x, y]: [f32; 2]| at(532.0 + (x - SYMBOL_BOX[0]) * u, 196.0 + (y - SYMBOL_BOX[1]) * u);
    // (Under the folds two faces share: nothing of the sun shows between them.)
    for (a, b, face) in [([395.0, 52.0], [400.0, 212.0], 1), ([404.0, 371.0], [386.0, 494.0], 3)] {
        let [r, g, b2] = SYMBOL[face].1;
        p.line_segment([place(a), place(b)], Stroke::new(1.5, Color32::from_rgb(r, g, b2)));
    }
    for (face, [r, g, b]) in SYMBOL {
        p.add(egui::Shape::convex_polygon(face.iter().map(|q| place(*q)).collect(), Color32::from_rgb(r, g, b), Stroke::NONE));
    }
    // The dark the words are read on.
    let shade = Color32::from_rgb(14, 7, 9);
    let columns: Vec<_> = [(0.0, 1.0), (0.08, 1.0), (0.36, 0.8), (0.64, 0.0)]
        .into_iter()
        .map(|(x, a)| [s.top(), s.bottom()].map(|y| (pos2(s.left() + s.width() * x, y), shade.gamma_multiply(a))).to_vec())
        .collect();
    sheet(p, &columns);
}

impl App {
    /// The cover, over the whole window.
    pub(super) fn draw_cover(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let s = ui.max_rect();
        let enter = self.keys(ctx) && !self.pad_version();
        if !self.cover {
            // A key opened a page: it is there from the next frame on.
            ctx.request_repaint();
        }
        if self.page_at == f64::INFINITY {
            self.page_at = ui.input(|i| i.time);
        }
        let shown = self.entered(ui, 0.25);
        ui.painter().rect_filled(s, CornerRadius::ZERO, c::FRAME);
        ui.scope_builder(egui::UiBuilder::new().max_rect(s), |ui| {
            ui.set_opacity(shown);
            art(ui.painter(), s);
            self.cover_words(ui, ctx, s);
        });
        if enter && self.root.layer.is_some() {
            self.play_as(ctx, play::Mode::Usual);
        }
        // The version for a pad is coming: its card over all of this.
        if self.pad_version() {
            let now = ui.input(|i| i.time);
            self.presentation(ui, s, s.min, now);
        }
    }

    fn cover_words(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, s: Rect) {
        let k = (s.width() / ART[0]).min(s.height() / ART[1]).clamp(0.8, 1.4);
        let left = s.left() + 48.0 * k;
        // The pages, at the top.
        let mut x = s.left() + 20.0;
        for (key, page) in [("cover_settings", 0), ("tab_mods", P_MODS), ("tab_saves", P_SAVES), ("tab_logs", P_LOGS)] {
            let word = self.t(key);
            let r = Rect::from_min_size(pos2(x, s.top() + 9.0), vec2(text_w(ui, word, strong()) + 24.0, 30.0));
            let resp = ui.interact(r, egui::Id::unique(("cover_nav", key)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            let t = fade(ui, resp.id, resp.hovered());
            ui.painter().rect_filled(r, CornerRadius::same(8), Color32::WHITE.gamma_multiply(0.09 * t));
            paint_text(ui, r.center(), Align2::CENTER_CENTER, word, strong(), mix(WARM, c::WHITE, t));
            if resp.clicked() {
                self.go(page);
            }
            x = r.right() + 4.0;
        }
        self.nav_end = x;
        // The name, its stroke, "by Pinex" and what it is for.
        let top = s.center().y - 172.0 * k;
        let name = paint_text(ui, pos2(left, top + 39.0 * k), Align2::LEFT_CENTER, "AURIX", display(78.0 * k), c::TEXT);
        let rx = paint_text(ui, pos2(name.right() + 15.0 * k, top + 39.0 * k), Align2::LEFT_CENTER, "RX", display(78.0 * k), c::ACCENT);
        let wide = rx.right() - left + 16.0 * k;
        let line = Rect::from_min_size(pos2(left - 8.0 * k, top + 77.0 * k), vec2(wide, wide * chrome::STROKE_BOX[3] / chrome::STROKE_BOX[2]));
        let p = ui.painter().clone();
        self.stroke(&p, line, 1.0, Color32::WHITE);
        paint_text(ui, pos2(rx.right(), top + 105.0 * k), Align2::RIGHT_TOP, "by Pinex", font(13.0 * k, "semibold"), WARM_LOW);
        paint_text(ui, pos2(left + 3.0, top + 135.0 * k), Align2::LEFT_TOP, self.t("cover_tag"), font(15.0 * k, "semibold"), WARM);
        // PLAY, and the quick choices beside it.
        let y = top + 181.0 * k;
        let play = self.play_button(ui, ctx, pos2(left, y), 50.0, false);
        let word = self.t("cover_quick");
        let q = Rect::from_min_size(pos2(play.right() + 12.0, y), vec2(text_w(ui, word, strong()) + 64.0, 50.0));
        let resp = ui.interact(q, egui::Id::unique("cover_quick"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let t = fade(ui, resp.id, resp.hovered() || self.quick);
        ui.painter().rect_filled(q, CornerRadius::same(14), Color32::WHITE.gamma_multiply(0.09 + 0.07 * t));
        paint_text(ui, pos2(q.left() + 26.0, q.center().y), Align2::CENTER_CENTER, "\u{E9E9}", icon(15.0), c::TEXT);
        paint_text(ui, pos2(q.left() + 44.0, q.center().y), Align2::LEFT_CENTER, word, strong(), c::TEXT);
        if resp.clicked() {
            self.quick = !self.quick;
        }
        self.cover_facts(ui, pos2(left, q.bottom() + 22.0));
        // The state and the version, at the bottom; the shaders' bar in their place while they are prepared.
        if self.prep.is_some() {
            let bar = Rect::from_min_max(pos2(s.left(), s.bottom() - FOOTER_H), s.max);
            ui.painter().rect_filled(bar, CornerRadius::ZERO, c::FRAME);
            self.prep_footer(ui, bar);
        } else {
            self.state_chip(ui, pos2(left - 17.0, s.bottom() - 37.0));
            let card = Rect::from_min_size(pos2(s.right() - 20.0 - 200.0, s.bottom() - 20.0 - 52.0), vec2(200.0, 52.0));
            self.rail_version(ui, card);
        }
        if self.quick {
            self.quick_panel(ctx, q, play.left());
        }
    }

    /// The last session, the card and its memory, in one plate.
    fn cover_facts(&mut self, ui: &egui::Ui, at: Pos2) {
        let last = perf::Last::from_text(self.s.get("perf_last"));
        let (gpu, vram) = self.hw.as_ref().map_or_else(|| ("—".to_owned(), 0.0), |h| (gpu_short(&h.gpu), h.vram_gb));
        let fit = perf::vram_fit(&self.s, vram, self.screen(), self.has_ray_tracing());
        let memory = if fit.verdict == perf::Verdict::Unknown { "—".to_owned() } else { format!("{} {}", self.dec(fit.total, 1), fmt(self.t("perf_vram_of"), &[&self.dec(fit.budget, 1)])) };
        let none = || "—".to_owned();
        let facts = [
            (self.t("cover_last"), last.as_ref().map_or_else(none, |l| self.ago(l.stamp as i64))),
            (self.t("cover_fps"), last.as_ref().map_or_else(none, |l| format!("{:.0}", l.fps))),
            (self.t("cover_card"), gpu),
            (self.t("perf_vram"), memory),
        ];
        let widths = facts.each_ref().map(|(what, is)| text_w(ui, what, small()).max(text_w(ui, is, font(14.5, "semibold"))));
        let plate = Rect::from_min_size(at, vec2(widths.iter().sum::<f32>() + 28.0 * 3.0 + 40.0, 64.0));
        ui.painter().rect_filled(plate, CornerRadius::same(14), Color32::from_black_alpha(130));
        let mut x = plate.left() + 20.0;
        for ((what, is), w) in facts.iter().zip(widths) {
            paint_text(ui, pos2(x, plate.top() + 13.0), Align2::LEFT_TOP, what, small(), WARM_LOW);
            paint_text(ui, pos2(x, plate.top() + 30.0), Align2::LEFT_TOP, is, font(14.5, "semibold"), c::TEXT);
            x += w + 28.0;
        }
    }

    /// The choices changed most, under their button: the same ones the pages have.
    fn quick_panel(&mut self, ctx: &egui::Context, button: Rect, left: f32) {
        // Under its button, or over it in a window with no room there.
        let tall = 226.0;
        let up = button.bottom() + 12.0 + tall > ctx.content_rect().bottom() && button.top() > tall + 12.0;
        let (at, pivot) = if up { (button.top() - 12.0, Align2::LEFT_BOTTOM) } else { (button.bottom() + 12.0, Align2::LEFT_TOP) };
        let shown = egui::Area::new(egui::Id::unique("quick_panel")).order(egui::Order::Foreground).pivot(pivot).fixed_pos(pos2(left, at)).constrain(true).show(ctx, |ui| {
            let frame = egui::Frame::new().fill(Color32::from_rgb(27, 27, 32)).stroke(Stroke::new(1.0, Color32::from_rgb(55, 55, 63))).corner_radius(CornerRadius::same(14)).inner_margin(egui::Margin::symmetric(18, 14));
            frame.show(ui, |ui| {
                let presets: Vec<Seg> = self.preset_list().into_iter().map(|p| p.0).collect();
                ui.set_width(segmented_w(ui, &presets).max(420.0));
                ui.spacing_mut().item_spacing.y = 8.0;
                ui.label(RichText::new(self.t("presets_row")).font(strong()).color(c::TEXT));
                if let Some(n) = segmented(ui, "quick_presets", &presets) {
                    self.take_preset(n);
                }
                ui.add_space(4.0);
                let line = |ui: &mut egui::Ui, word: &str, control: &mut dyn FnMut(&mut egui::Ui)| {
                    ui.allocate_ui_with_layout(vec2(ui.available_width(), 34.0), Layout::left_to_right(Align::Center), |ui| {
                        ui.label(RichText::new(word).font(strong()).color(c::TEXT));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| control(ui));
                    });
                };
                let (values, labels) = self.choices("frame_generation");
                let mut now = self.s.get("frame_generation").to_owned();
                line(ui, self.t("framegen"), &mut |ui| {
                    picker(ui, "quick_framegen", &values, &labels, &mut now, 200.0);
                });
                if now != self.s.get("frame_generation") {
                    self.s.set("frame_generation", now);
                }
                for key in ["skip_intro", "close_on_play"] {
                    let mut on = self.s.on(key);
                    line(ui, self.t(key), &mut |ui| {
                        toggle(ui, &mut on);
                    });
                    if on != self.s.on(key) {
                        self.s.set(key, if on { "on" } else { "off" });
                    }
                }
            });
        });
        // A click anywhere else, or Escape, closes it (not one in a list it opened).
        let (pressed, at, out) = ctx.input(|i| (i.pointer.any_pressed(), i.pointer.interact_pos(), i.key_pressed(egui::Key::Escape)));
        let inside = at.is_some_and(|p| shown.response.rect.contains(p) || button.contains(p));
        if (out || (pressed && !inside)) && !egui::Popup::is_any_open(ctx) {
            self.quick = false;
            ctx.request_repaint();
        }
    }
}
