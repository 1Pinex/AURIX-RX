//! AURIX 0.4.31: the window's own frame: the title bar's buttons (minimize, maximize, close) in
//! AURIX's style instead of Windows' black bar, the edges that resize it, the opening card and
//! the community's row.
//! All of it is painted shapes: nothing loaded, nothing kept between frames but two times.

use eframe::egui::{self, Align2, Color32, CornerRadius, Rect, Sense, Stroke, pos2, vec2};

use super::pad_art::{P, raster};
use super::widgets::{fade, mix, paint_text};
use super::{App, c, display, font, icon};

/// The title bar's height (the drag strip over the page, the buttons at its right).
pub const BAR_H: f32 = 34.0;
/// The opening card's corners' radius.
const CARD_R: f32 = 18.0;
/// How long the opening card shows.
pub(super) const SPLASH_SECS: f32 = 1.6;
/// The invisible border that resizes the window.
const EDGE: f32 = 5.0;
/// AURIX 0.4.36: the window's corners' radius, and its buttons' ink.
const WINDOW_R: f32 = 16.0;
const ARROW: Color32 = Color32::from_rgb(216, 216, 222);

/// AURIX's symbol: the faces of a folded arrow, each convex, clockwise, and its colour: white over red.
type Face = (&'static [[f32; 2]], [u8; 3]);
pub const SYMBOL: [Face; 4] = [
    (&[[395.0, 52.0], [400.0, 212.0], [294.0, 390.0], [42.0, 597.0]], [255, 255, 255]),
    (&[[395.0, 52.0], [714.0, 537.0], [515.0, 388.0], [400.0, 212.0]], [198, 202, 211]),
    (&[[404.0, 371.0], [386.0, 494.0], [240.0, 560.0]], [255, 43, 61]),
    (&[[404.0, 371.0], [716.0, 568.0], [386.0, 494.0]], [207, 20, 38]),
];
/// Where it is in its own measure: left, top, width, height.
pub const SYMBOL_BOX: [f32; 4] = [42.0, 52.0, 674.0, 545.0];

/// The stroke under the symbol and the name, in two pieces, in the same measure as the symbol; and where it is.
const STROKE: [&[P]; 2] = [
    &[
        [44.0, 685.0], [130.0, 658.0], [218.0, 634.0], [360.0, 604.0], [502.0, 584.0], [655.0, 583.0], [715.0, 577.0], [808.0, 560.0], [928.0, 547.0], [869.0, 561.0],
        [985.0, 554.0], [1098.0, 546.0], [983.0, 556.0], [830.0, 571.0], [699.0, 591.0], [524.0, 618.0], [360.0, 649.0], [115.0, 693.0], [262.0, 655.0],
    ],
    &[
        [748.0, 534.0], [830.0, 517.0], [913.0, 501.0], [1092.0, 474.0], [1305.0, 452.0], [1503.0, 437.0], [1722.0, 424.0], [1927.0, 415.0], [2126.0, 414.0], [1979.0, 423.0],
        [1792.0, 440.0], [1650.0, 457.0], [1546.0, 472.0], [1365.0, 498.0], [1188.0, 525.0], [1333.0, 495.0], [1480.0, 471.5], [1256.0, 496.0], [1125.0, 513.0], [1054.0, 529.0],
        [1092.0, 518.0], [904.0, 545.0], [969.0, 528.0],
    ],
];
pub const STROKE_BOX: [f32; 4] = [42.0, 412.0, 2086.0, 283.0];

/// The symbol, `tall` pixels high: each pixel is looked at in 8 by 8 places.
fn symbol_image(tall: usize) -> egui::ColorImage {
    const N: usize = 8;
    let [left, top, width, height] = SYMBOL_BOX;
    let unit = height / tall as f32;
    let wide = (width / unit).ceil() as usize;
    let inside = |face: &[[f32; 2]], x: f32, y: f32| {
        (0..face.len()).all(|i| {
            let ([ax, ay], [bx, by]) = (face[i], face[(i + 1) % face.len()]);
            (bx - ax) * (y - ay) - (by - ay) * (x - ax) >= 0.0
        })
    };
    let mut pixels = Vec::with_capacity(wide * tall);
    for py in 0..tall {
        for px in 0..wide {
            let mut sum = [0u32; 4];
            for s in 0..N * N {
                let x = left + (px as f32 + ((s % N) as f32 + 0.5) / N as f32) * unit;
                let y = top + (py as f32 + ((s / N) as f32 + 0.5) / N as f32) * unit;
                if let Some((_, ink)) = SYMBOL.iter().find(|(face, _)| inside(face, x, y)) {
                    for (all, one) in sum.iter_mut().zip(ink.iter().chain(&[255])) {
                        *all += u32::from(*one);
                    }
                }
            }
            let [r, g, b, a] = sum.map(|v| (v / (N * N) as u32) as u8);
            pixels.push(Color32::from_rgba_premultiplied(r, g, b, a));
        }
    }
    egui::ColorImage::new([wide, tall], pixels)
}

impl App {
    /// The buttons at the window's top right and the strip that moves it (double click: maximize).
    pub(super) fn title_bar(&mut self, ctx: &egui::Context) {
        let screen = ctx.content_rect();
        let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let (bw, end) = (36.0, 8.0);
        let buttons = screen.right() - bw * 3.0 - end;
        // AURIX 0.4.36: past what is clicked under it: the cover's words, or the name over the rail (the way to the cover).
        let from = if self.pad_version() { screen.left() } else if self.cover { self.nav_end } else { screen.left() + super::RAIL_W };
        let strip = Rect::from_min_max(pos2(from.min(buttons), screen.top()), pos2(buttons, screen.top() + BAR_H));
        egui::Area::new(egui::Id::unique("aurix_bar")).order(egui::Order::Middle).fixed_pos(screen.min).interactable(true).show(ctx, |ui| {
            // The strip under the rail's wordmark and over the page moves the window.
            let drag = ui.interact(strip, egui::Id::unique("aurix_bar_drag"), Sense::click_and_drag());
            if drag.double_clicked() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!max));
            } else if drag.drag_started_by(egui::PointerButton::Primary) {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            // AURIX 0.4.36: thin arrows without a colour of their own: down puts it away, up makes it larger, both bring
            // it back to its size; a cross closes it.
            for kind in 0..3 {
                let mut r = Rect::from_min_size(pos2(buttons + bw * kind as f32, screen.top()), vec2(bw, BAR_H + 4.0));
                if kind == 2 {
                    // (To the very corner: the pointer thrown there closes it.)
                    r.max.x = screen.right();
                }
                let resp = ui.interact(r, egui::Id::unique(("aurix_bar_btn", kind)), Sense::click());
                let t = fade(ui, resp.id, resp.hovered());
                let (fill, ink) = if kind == 2 {
                    (c::ACCENT.gamma_multiply(t * if resp.is_pointer_button_down_on() { 0.8 } else { 1.0 }), mix(ARROW, c::WHITE, t))
                } else {
                    (Color32::WHITE.gamma_multiply(t * 0.12), mix(ARROW, c::WHITE, t))
                };
                let mid = pos2(r.left() + bw / 2.0, screen.top() + 21.0);
                ui.painter().rect_filled(Rect::from_center_size(mid, vec2(30.0, 26.0)), CornerRadius::same(8), fill);
                window_sign(ui.painter(), mid, if kind == 1 && max { 3 } else { kind }, ink);
                if resp.clicked() {
                    match kind {
                        0 => ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
                        1 => ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!max)),
                        _ => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                    }
                }
            }
        });
        // A hairline round the window (Windows 10 draws none round a window without its frame).
        if !max {
            let cut = matches!(self.shape_at, Some(Some(_))) && !self.round_11;
            ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("aurix_edge"))).rect_stroke(
                screen.shrink(if cut { 1.0 } else { 0.5 }),
                CornerRadius::same(if cut { WINDOW_R as u8 } else { 0 }),
                Stroke::new(1.0, c::LINE),
                egui::StrokeKind::Inside,
            );
            self.edges(ctx, screen);
        }
    }

    /// AURIX 0.4.36: the window's corners rounded, but where it has the whole screen. Windows 11 rounds them itself;
    /// on Windows 10 the window is cut to the shape, again each time its size changes.
    pub(super) fn shape(&mut self, ctx: &egui::Context) {
        if self.shot.is_some() || !self.splash_done || self.frames < 2 {
            return;
        }
        let ppp = ctx.pixels_per_point();
        let (whole, away) = ctx.input(|i| {
            let v = i.viewport();
            (v.maximized == Some(true) || v.fullscreen == Some(true) || self.mode_full(), v.minimized == Some(true))
        });
        if away {
            return;
        }
        let size = ctx.content_rect().size() * ppp;
        let want = (!whole).then(|| [size.x.round() as i32, size.y.round() as i32]);
        if self.shape_at == Some(want) {
            return;
        }
        if self.shape_at.is_none() {
            self.round_11 = round_by_windows();
        }
        if want.is_none() {
            round_window(None);
        } else if !self.round_11 {
            round_window(Some((WINDOW_R * ppp).round() as i32));
        }
        self.shape_at = Some(want);
        ctx.request_repaint();
    }

    /// The window's edges and corners resize it.
    fn edges(&self, ctx: &egui::Context, s: Rect) {
        use egui::{CursorIcon as C, ResizeDirection as D};
        let Some(p) = ctx.pointer_hover_pos() else { return };
        let (l, r, t, b) = (p.x - s.left() < EDGE, s.right() - p.x < EDGE, p.y - s.top() < EDGE, s.bottom() - p.y < EDGE);
        let dir = match (l, r, t, b) {
            (true, _, true, _) => Some((D::NorthWest, C::ResizeNwSe)),
            (_, true, true, _) => Some((D::NorthEast, C::ResizeNeSw)),
            (true, _, _, true) => Some((D::SouthWest, C::ResizeNeSw)),
            (_, true, _, true) => Some((D::SouthEast, C::ResizeNwSe)),
            (true, ..) => Some((D::West, C::ResizeHorizontal)),
            (_, true, ..) => Some((D::East, C::ResizeHorizontal)),
            (_, _, true, _) => Some((D::North, C::ResizeVertical)),
            (_, _, _, true) => Some((D::South, C::ResizeVertical)),
            _ => None,
        };
        if let Some((d, cursor)) = dir {
            ctx.set_cursor_icon(cursor);
            if ctx.input(|i| i.pointer.primary_pressed()) {
                ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(d));
            }
        }
    }

    /// AURIX 0.4.31: the opening: the window starts as a small card in the middle of the screen
    /// (the app's mark pulsing, its name, a line, a red stretch running along a thin track) while
    /// the launcher gets ready; then it takes its own size and the page comes in. True while the
    /// card shows (nothing else is drawn).
    pub(super) fn splash(&mut self, ctx: &egui::Context) -> bool {
        if self.splash_done || self.shot.is_some() {
            return false;
        }
        let now = ctx.input(|i| i.time);
        let t0 = *self.opened_at.get_or_insert(now);
        let e = (now - t0) as f32;
        if e >= SPLASH_SECS {
            self.splash_done = true;
            self.open_full(ctx);
            return false;
        }
        ctx.request_repaint();
        // The window itself cut to the card's rounded shape (Windows 10 shows a see-through
        // window's bare corners black, and a line along its top): once it is on the screen.
        if !self.rounded {
            let ppp = ctx.pixels_per_point();
            // The cut a little rounder outside the card's own corner (its smooth edge stays in).
            self.rounded = round_window(Some(((CARD_R - 4.0) * ppp).round() as i32));
            if self.rounded {
                super::clear_behind();
                ctx.all_styles_mut(|st| st.visuals.panel_fill = Color32::TRANSPARENT);
            }
        }
        let s = ctx.content_rect();
        // The card is the whole window; what is on it comes in and leaves on its own.
        let inn = smooth(e / 0.28);
        let out = 1.0 - smooth((e - (SPLASH_SECS - 0.2)) / 0.2);
        let a = inn.min(out);
        // Only the card: nothing past its rounded corners.
        let card = s.shrink(1.0);
        let p = ctx.layer_painter(egui::LayerId::background());
        let r = CornerRadius::same(CARD_R as u8);
        p.rect_filled(card, r, c::FRAME);
        p.rect_stroke(card, r, Stroke::new(1.0, c::LINE), egui::StrokeKind::Inside);
        // The mark, breathing, over a soft red glow.
        let mid = pos2(card.center().x, card.top() + card.height() * 0.34);
        let breath = 0.5 + 0.5 * (e * 3.2).sin();
        for (rad, k) in [(58.0, 0.05), (40.0, 0.07)] {
            p.circle_filled(mid, rad, c::ACCENT.gamma_multiply(k * a * (0.7 + 0.3 * breath)));
        }
        self.symbol(&p, mid, 60.0, a);
        // The name (AURIX white, RX red) and "by Pinex", then the line.
        let name = p.layout_no_wrap("AURIX".into(), display(26.0), c::TEXT.gamma_multiply(a));
        let rx = p.layout_no_wrap("RX".into(), display(26.0), c::ACCENT.gamma_multiply(a));
        let w = name.size().x + 6.0 + rx.size().x;
        let ny = card.top() + card.height() * 0.58;
        let x0 = card.center().x - w / 2.0;
        p.galley(pos2(x0, ny), name.clone(), Color32::WHITE);
        p.galley(pos2(x0 + name.size().x + 6.0, ny), rx, Color32::WHITE);
        let by = p.layout_no_wrap("by Pinex".into(), font(11.0, "semibold"), c::SUBTLE.gamma_multiply(a));
        p.galley(pos2(card.center().x - by.size().x / 2.0, ny + name.size().y), by, Color32::WHITE);
        let line = p.layout_no_wrap(self.t("splash_line").to_owned(), egui::FontId::proportional(12.5), c::MUTED.gamma_multiply(a));
        p.galley(pos2(card.center().x - line.size().x / 2.0, card.bottom() - 62.0), line, Color32::WHITE);
        // The track and the red stretch running along it (ease in and out, as Windows' own).
        let track = Rect::from_center_size(pos2(card.center().x, card.bottom() - 32.0), vec2(card.width() - 100.0, 2.0));
        p.rect_filled(track, CornerRadius::same(1), c::RAISE_HI.gamma_multiply(a));
        let run = (e / 1.1).fract();
        let k = run * run * (3.0 - 2.0 * run);
        let len = track.width() * 0.32;
        let x = track.left() - len + (track.width() + len) * k;
        let seg = Rect::from_min_max(pos2(x.max(track.left()), track.top()), pos2((x + len).min(track.right()), track.bottom()));
        if seg.width() > 0.0 {
            // A soft glow under the red line, then the line.
            p.rect_filled(seg.expand2(vec2(0.0, 2.0)), CornerRadius::same(2), c::ACCENT.gamma_multiply(0.18 * a));
            p.rect_filled(seg, CornerRadius::same(1), c::ACCENT.gamma_multiply(a));
        }
        true
    }

    /// The window at its own size, in the middle of the screen, and the blur behind it.
    fn open_full(&mut self, ctx: &egui::Context) {
        let [w, h] = self.full_size;
        // The window's own shape and look again (no cut), before it takes its size.
        round_window(None);
        super::style(ctx);
        ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(vec2(820.0, 520.0)));
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(w, h)));
        if let Some(m) = ctx.input(|i| i.viewport().monitor_size) {
            let at = pos2(((m.x - w) / 2.0).max(0.0), ((m.y - h) / 2.0).max(0.0));
            ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(at));
        }
        self.keep_glass(ctx);
        self.page_at = f64::INFINITY;
        ctx.request_repaint();
    }

    /// AURIX 0.4.32: the symbol's picture, `height` tall on the window, and its size there: made once for
    /// each size, so its edges are as sharp as the text's.
    pub(super) fn symbol_texture(&mut self, ctx: &egui::Context, height: f32) -> (egui::TextureId, egui::Vec2) {
        let ppp = ctx.pixels_per_point();
        let tall = ((height * ppp).round() as usize).clamp(8, 512);
        let at = self.symbol.iter().position(|(t, _)| *t == tall).unwrap_or_else(|| {
            // (The window's size changes the sizes asked for: the oldest go.)
            if self.symbol.len() >= 8 {
                drop(self.symbol.remove(0));
            }
            self.symbol.push((tall, ctx.load_texture("aurix_symbol", symbol_image(tall), egui::TextureOptions::LINEAR)));
            self.symbol.len() - 1
        });
        let texture = &self.symbol[at].1;
        (texture.id(), texture.resolution_vec2() / ppp)
    }

    /// The symbol around `mid`, `height` tall; where it is.
    pub(super) fn symbol(&mut self, p: &egui::Painter, mid: egui::Pos2, height: f32, shown: f32) -> Rect {
        let ppp = p.ctx().pixels_per_point();
        let (texture, size) = self.symbol_texture(p.ctx(), height);
        let min = mid - size / 2.0;
        let rect = Rect::from_min_size(pos2((min.x * ppp).round() / ppp, (min.y * ppp).round() / ppp), size);
        p.image(texture, rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE.gamma_multiply(shown));
        rect
    }

    /// The stroke in `r`: as much of it as `shown` says, from its left on; `ink` over its own colours.
    pub(super) fn stroke(&mut self, p: &egui::Painter, r: Rect, shown: f32, ink: Color32) {
        let ppp = p.ctx().pixels_per_point();
        let size = [r.width(), r.height()].map(|v| ((v * ppp).round() as usize).clamp(4, 2400));
        let at = self.strokes.iter().position(|(s, _)| *s == size).unwrap_or_else(|| {
            if self.strokes.len() >= 6 {
                drop(self.strokes.remove(0));
            }
            let reds = [[Color32::from_rgb(214, 14, 34), Color32::from_rgb(140, 6, 20)], [Color32::from_rgb(255, 40, 58), Color32::from_rgb(208, 14, 34)]];
            let fills: Vec<_> = STROKE.iter().zip(reds).map(|(all, reds)| (all.to_vec(), reds)).collect();
            let unit = [STROKE_BOX[2] / size[0] as f32, STROKE_BOX[3] / size[1] as f32];
            let image = raster(&fills, [STROKE_BOX[0], STROKE_BOX[1]], unit, size);
            self.strokes.push((size, p.ctx().load_texture("aurix_stroke", image, egui::TextureOptions::LINEAR)));
            self.strokes.len() - 1
        });
        let k = shown.clamp(0.0, 1.0);
        let part = Rect::from_min_size(r.min, vec2(r.width() * k, r.height()));
        p.image(self.strokes[at].1.id(), part, Rect::from_min_max(pos2(0.0, 0.0), pos2(k, 1.0)), ink);
    }

    /// The name with the symbol before it and the stroke under both, `size` its letters: from `left` on, `y` the symbol's
    /// middle (`bare`: its place alone). Where the name and the whole of it are.
    pub(super) fn logo(&mut self, ui: &egui::Ui, left: f32, y: f32, size: f32, bare: bool) -> (Rect, Rect) {
        let k = size / 28.0;
        let mark = self.symbol(ui.painter(), pos2(left + 23.0 * k, y), 37.0 * k, if bare { 0.0 } else { 1.0 });
        let name = paint_text(ui, pos2(mark.right() + 8.0 * k, y - 6.5 * k), Align2::LEFT_CENTER, "AURIX", display(size), c::TEXT);
        let rx = paint_text(ui, pos2(name.right() + 5.0 * k, y - 6.5 * k), Align2::LEFT_CENTER, "RX", display(size), c::ACCENT);
        let line = Rect::from_min_max(pos2(mark.left() - 3.0 * k, y + 8.5 * k), pos2(rx.right() + 3.0 * k, y + 29.0 * k));
        let p = ui.painter().clone();
        self.stroke(&p, line, 1.0, Color32::WHITE);
        (name.union(rx), mark.union(line))
    }

    /// AURIX 0.4.31: the community's server, a row of its own between the version and "Support
    /// AURIX": a blue chat mark (not the service's own logo), "Discord" and a line; it opens the
    /// invitation in the browser. `brief`: its mark and name alone.
    pub(super) fn rail_community(&mut self, ui: &mut egui::Ui, card: Rect, brief: bool) {
        const BLUE: Color32 = Color32::from_rgb(88, 101, 242);
        let resp = ui
            .interact(card, egui::Id::unique("rail_community"), Sense::click())
            .on_hover_text(self.t("discord_tip"))
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let t = fade(ui, resp.id, resp.hovered());
        if resp.clicked() {
            crate::paths::open(crate::paths::DISCORD_URL);
        }
        if brief {
            ui.painter().rect_filled(card, CornerRadius::same(8), mix(BLUE, Color32::WHITE, t * 0.12));
            return super::shell::link_word(ui, card, "\u{E8BD}", "Discord", Color32::WHITE);
        }
        ui.painter().rect_filled(card, CornerRadius::same(8), mix(c::HOVER, c::RAISE, t));
        ui.painter().rect_stroke(card, CornerRadius::same(8), Stroke::new(1.0, mix(c::LINE_FRAME, BLUE.gamma_multiply(0.7), t)), egui::StrokeKind::Inside);
        let chip = Rect::from_center_size(pos2(card.left() + 22.0, card.center().y), vec2(24.0, 24.0));
        ui.painter().rect_filled(chip, CornerRadius::same(7), BLUE);
        paint_text(ui, chip.center(), Align2::CENTER_CENTER, "\u{E8BD}", icon(12.0), Color32::WHITE);
        let (tx, room) = (card.left() + 43.0, card.width() - 43.0 - 26.0);
        super::widgets::paint_cut(ui, pos2(tx, card.top() + 5.0), "Discord", super::strong(), c::TEXT, room);
        super::widgets::paint_cut(ui, pos2(tx, card.top() + 23.0), self.t("discord_sub"), super::small(), c::NOTE, room);
        paint_text(ui, pos2(card.right() - 14.0, card.center().y), Align2::CENTER_CENTER, "\u{E8A7}", icon(11.0), mix(c::SUBTLE, c::TEXT, t));
    }
}

/// The signs of the window's buttons: 0 an arrow down, 1 one up, 2 a cross, 3 both arrows; thin lines, round at their ends.
fn window_sign(p: &egui::Painter, mid: egui::Pos2, kind: usize, ink: Color32) {
    let line = |points: &[[f32; 2]]| {
        let points: Vec<_> = points.iter().map(|[x, y]| mid + vec2(*x, *y)).collect();
        for end in [points[0], points[points.len() - 1]] {
            p.circle_filled(end, 0.75, ink);
        }
        p.add(egui::Shape::line(points, Stroke::new(1.5, ink)));
    };
    match kind {
        0 => line(&[[-4.5, -2.2], [0.0, 2.3], [4.5, -2.2]]),
        1 => line(&[[-4.5, 2.2], [0.0, -2.3], [4.5, 2.2]]),
        3 => {
            line(&[[-3.6, -2.0], [0.0, -5.6], [3.6, -2.0]]);
            line(&[[-3.6, 2.0], [0.0, 5.6], [3.6, 2.0]]);
        }
        _ => {
            line(&[[-4.0, -4.0], [4.0, 4.0]]);
            line(&[[4.0, -4.0], [-4.0, 4.0]]);
        }
    }
}

/// Windows 11 rounds this thread's visible windows itself (`DWMWA_WINDOW_CORNER_PREFERENCE`, round), its edge smooth
/// and its shadow kept; false on Windows 10, which knows no such thing.
fn round_by_windows() -> bool {
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{EnumThreadWindows, IsWindowVisible};
    unsafe extern "system" fn each(hwnd: HWND, done: LPARAM) -> windows_sys::core::BOOL {
        let round: u32 = 2;
        // SAFETY: a window of this thread; an attribute of four bytes; `done` is the flag below.
        unsafe {
            if IsWindowVisible(hwnd) != 0 && DwmSetWindowAttribute(hwnd, 33, (&raw const round).cast(), 4) == 0 {
                *(done as *mut bool) = true;
            }
        }
        1
    }
    let mut done = false;
    // SAFETY: the windows of this thread, each given to `each` with the flag.
    unsafe { EnumThreadWindows(GetCurrentThreadId(), Some(each), (&raw mut done) as LPARAM) };
    done
}

/// Cuts this thread's visible window to a rounded rectangle of corner radius `r` pixels, or
/// gives it back its whole shape (`None`). True if a visible window was found.
fn round_window(r: Option<i32>) -> bool {
    use windows_sys::Win32::Foundation::{HWND, LPARAM, RECT};
    use windows_sys::Win32::Graphics::Gdi::{CreateRoundRectRgn, SetWindowRgn};
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{EnumThreadWindows, GetWindowRect, IsWindowVisible};
    struct Ask {
        r: Option<i32>,
        found: bool,
    }
    unsafe extern "system" fn each(hwnd: HWND, l: LPARAM) -> windows_sys::core::BOOL {
        // SAFETY: `l` is the `Ask` below, alive for the whole enumeration; a window of this
        // thread; the region made is the window's from then on (the system frees it).
        unsafe {
            let ask = &mut *(l as *mut Ask);
            if IsWindowVisible(hwnd) == 0 {
                return 1;
            }
            match ask.r {
                Some(r) => {
                    let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                    if GetWindowRect(hwnd, &mut rc) == 0 {
                        return 1;
                    }
                    let (w, h) = (rc.right - rc.left, rc.bottom - rc.top);
                    // A pixel in on every side: the line Windows 10 draws along the top is cut too.
                    let rgn = CreateRoundRectRgn(1, 1, w, h, 2 * r, 2 * r);
                    if !rgn.is_null() {
                        SetWindowRgn(hwnd, rgn, 1);
                        ask.found = true;
                    }
                }
                None => {
                    SetWindowRgn(hwnd, std::ptr::null_mut(), 1);
                    ask.found = true;
                }
            }
        }
        1
    }
    let mut ask = Ask { r, found: false };
    // SAFETY: the windows of this thread, each given to `each` with `ask`.
    unsafe { EnumThreadWindows(GetCurrentThreadId(), Some(each), (&raw mut ask) as LPARAM) };
    ask.found
}

pub(super) fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_symbol_has_all_its_faces_and_nothing_around_them() {
        let image = symbol_image(109);
        let (w, h) = (image.width(), image.height());
        assert_eq!((w, h), (135, 109));
        // A point inside each face, in the symbol's own measure.
        for ([x, y], [r, g, b]) in [([280.0, 330.0], SYMBOL[0].1), ([520.0, 330.0], SYMBOL[1].1), ([345.0, 480.0], SYMBOL[2].1), ([500.0, 480.0], SYMBOL[3].1)] {
            let (px, py) = (((x - 42.0) / 5.0) as usize, ((y - 52.0) / 5.0) as usize);
            assert_eq!(image.pixels()[py * w + px], Color32::from_rgb(r, g, b), "{x} {y}");
        }
        for (px, py) in [(0, 0), (w - 1, 0), (w - 1, h - 1), (w / 2, h - 1)] {
            assert_eq!(image.pixels()[py * w + px].a(), 0, "{px} {py}");
        }
    }
}
