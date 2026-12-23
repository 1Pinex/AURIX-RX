//! AURIX 0.4.31: the window's own frame: the title bar's buttons (minimize, maximize, close) in
//! AURIX's style instead of Windows' black bar, the edges that resize it, the opening card and
//! the community's row.
//! All of it is painted shapes: nothing loaded, nothing kept between frames but two times.

use eframe::egui::{self, Align2, Color32, CornerRadius, Rect, Sense, Stroke, pos2, vec2};

use super::widgets::{fade, mix, paint_text};
use super::{App, c, display, font, icon};

/// The title bar's height (the drag strip over the page, the buttons at its right).
pub const BAR_H: f32 = 34.0;
/// The opening card's corners' radius.
const CARD_R: f32 = 18.0;
/// How long the opening card shows.
const SPLASH_SECS: f32 = 1.6;
/// The invisible border that resizes the window.
const EDGE: f32 = 5.0;

impl App {
    /// The buttons at the window's top right and the strip that moves it (double click: maximize).
    pub(super) fn title_bar(&mut self, ctx: &egui::Context) {
        let screen = ctx.content_rect();
        let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let bw = 46.0;
        let strip = Rect::from_min_max(pos2(screen.left(), screen.top()), pos2(screen.right() - bw * 3.0, screen.top() + BAR_H));
        egui::Area::new(egui::Id::unique("aurix_bar")).order(egui::Order::Middle).fixed_pos(screen.min).interactable(true).show(ctx, |ui| {
            // The strip under the rail's wordmark and over the page moves the window.
            let drag = ui.interact(strip, egui::Id::unique("aurix_bar_drag"), Sense::click_and_drag());
            if drag.double_clicked() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!max));
            } else if drag.drag_started_by(egui::PointerButton::Primary) {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            let glyphs = [("\u{E921}", 0), ("\u{E922}", 1), ("\u{E8BB}", 2)];
            for (n, (g, kind)) in glyphs.into_iter().enumerate() {
                let g = if kind == 1 && max { "\u{E923}" } else { g };
                let r = Rect::from_min_size(pos2(screen.right() - bw * (3 - n) as f32, screen.top()), vec2(bw, BAR_H - 4.0));
                let resp = ui.interact(r, egui::Id::unique(("aurix_bar_btn", n)), Sense::click());
                let t = fade(ui, resp.id, resp.hovered());
                let (fill, ink) = if kind == 2 {
                    (c::ACCENT.gamma_multiply(t * if resp.is_pointer_button_down_on() { 0.8 } else { 1.0 }), mix(c::MUTED, c::WHITE, t))
                } else {
                    (c::RAISE_HI.gamma_multiply(t * 0.9), mix(c::MUTED, c::TEXT, t))
                };
                let round = if kind == 2 && !max { CornerRadius { ne: 0, sw: 8, nw: 0, se: 0 } } else { CornerRadius { sw: 8, se: 8, nw: 0, ne: 0 } };
                ui.painter().rect_filled(r.shrink2(vec2(2.0, 0.0)), round, fill);
                paint_text(ui, r.center(), Align2::CENTER_CENTER, g, icon(10.0), ink);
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
            ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("aurix_edge"))).rect_stroke(
                screen.shrink(0.5),
                CornerRadius::ZERO,
                Stroke::new(1.0, c::LINE),
                egui::StrokeKind::Inside,
            );
            self.edges(ctx, screen);
        }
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
        let side = 64.0 * (0.95 + 0.05 * breath);
        let tex = self.mark_texture(ctx);
        p.image(tex, Rect::from_center_size(mid, vec2(side, side)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE.gamma_multiply(a));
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
        if self.transparent {
            self.glass = super::glass_behind();
        }
        self.page_at = f64::INFINITY;
        ctx.request_repaint();
    }

    /// The app's mark (the window's icon), once as a texture.
    fn mark_texture(&mut self, ctx: &egui::Context) -> egui::TextureId {
        self.mark
            .get_or_insert_with(|| {
                let icon = super::window_icon();
                let img = egui::ColorImage::from_rgba_unmultiplied([icon.width as usize, icon.height as usize], &icon.rgba);
                ctx.load_texture("aurix_mark", img, egui::TextureOptions::LINEAR)
            })
            .id()
    }

    /// AURIX 0.4.31: the community's server, a row of its own between the version and "Support
    /// AURIX": a blue chat mark (not the service's own logo), "Discord" and a line; it opens the
    /// invitation in the browser.
    pub(super) fn rail_community(&mut self, ui: &mut egui::Ui, card: Rect) {
        const BLUE: Color32 = Color32::from_rgb(88, 101, 242);
        let resp = ui
            .interact(card, ui.scope_id().with("community"), Sense::click())
            .on_hover_text(self.t("discord_tip"))
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let t = fade(ui, resp.id, resp.hovered());
        ui.painter().rect_filled(card, CornerRadius::same(8), mix(c::HOVER, c::RAISE, t));
        ui.painter().rect_stroke(card, CornerRadius::same(8), Stroke::new(1.0, mix(c::LINE_FRAME, BLUE.gamma_multiply(0.7), t)), egui::StrokeKind::Inside);
        let chip = Rect::from_center_size(pos2(card.left() + 22.0, card.center().y), vec2(24.0, 24.0));
        ui.painter().rect_filled(chip, CornerRadius::same(7), BLUE);
        paint_text(ui, chip.center(), Align2::CENTER_CENTER, "\u{E8BD}", icon(12.0), Color32::WHITE);
        let (tx, room) = (card.left() + 43.0, card.width() - 43.0 - 26.0);
        super::widgets::paint_cut(ui, pos2(tx, card.top() + 5.0), "Discord", super::strong(), c::TEXT, room);
        super::widgets::paint_cut(ui, pos2(tx, card.top() + 23.0), self.t("discord_sub"), super::small(), c::NOTE, room);
        paint_text(ui, pos2(card.right() - 14.0, card.center().y), Align2::CENTER_CENTER, "\u{E8A7}", icon(11.0), mix(c::SUBTLE, c::TEXT, t));
        if resp.clicked() {
            crate::paths::open(crate::paths::DISCORD_URL);
        }
    }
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

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
