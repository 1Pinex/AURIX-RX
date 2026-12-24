//! AURIX 0.4.32: the small note at the side of the Play page's top, over the slants and never over the card's name: how
//! the version for a pad is opened. Once for each pad that is there, as the launcher opens or as it is connected.

use super::pad_art::pad_cap;
use super::*;
use crate::pad::{Key, Make};

/// It comes a moment after the page and the pad are there, stays, and goes (seconds).
const FIRST: f64 = 0.8;
const IN: f64 = 0.5;
const GOES: f64 = 5.6;
const OUT: f64 = 0.45;
/// The two presses, shown twice while it stays.
const PRESSES: [f64; 4] = [1.0, 1.3, 3.4, 3.7];
const PRESS: f64 = 0.28;
/// The least room it takes: narrower, it does not come.
const ROOM: f32 = 120.0;

/// Where it is `t` seconds after its pad came: how far to the side, how much of it shows, how far a press is, and in how
/// long it changes (0: at the next frame). None before it (in how long it comes) and once it went (never again).
fn passing(t: f64) -> (Option<(f32, f32, f32)>, Option<f64>) {
    if t < FIRST {
        return (None, Some(FIRST - t));
    }
    let t = t - FIRST;
    if t < IN {
        let k = 1.0 - (1.0 - t / IN).powi(3);
        return (Some(((1.0 - k) as f32 * 40.0, k as f32, 0.0)), Some(0.0));
    }
    if t < GOES {
        if let Some(p) = PRESSES.iter().find(|p| (**p..**p + PRESS).contains(&t)) {
            return (Some((0.0, 1.0, ((t - p) / PRESS) as f32)), Some(0.0));
        }
        let next = PRESSES.iter().copied().find(|p| *p > t).unwrap_or(GOES);
        return (Some((0.0, 1.0, 0.0)), Some(next - t));
    }
    if t < GOES + OUT {
        let k = ((t - GOES) / OUT).powi(2);
        return (Some((k as f32 * 16.0, 1.0 - k as f32, 0.0)), Some(0.0));
    }
    (None, None)
}

impl App {
    /// In the top `r` of the Play page, right of `from`, where its texts end.
    pub(super) fn pad_hint(&mut self, ui: &mut egui::Ui, r: Rect, from: f32) {
        let Some(since) = self.pad.hint else { return };
        if !self.s.on("pad_mode") || self.game_was_running || self.prep.is_some() || !self.page_at.is_finite() {
            return;
        }
        let right = r.right() - 14.0;
        let room = (right - from - 24.0).min(260.0);
        // (Its time is not used up where nobody could see it.)
        if room < ROOM || !ui.input(|i| i.focused) && since.is_infinite() {
            return;
        }
        let now = ui.input(|i| i.time);
        let since = if since.is_finite() { since } else { now };
        let (at, next) = passing(now - since);
        self.pad.hint = next.map(|_| since);
        let Some(next) = next else { return };
        ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(next.max(0.0)));
        let Some((aside, shows, press)) = at else { return };
        const CAP: f32 = 0.86;
        let cap_w = 22.0 * CAP;
        let tip = pad_mode::lines_of(ui, self.t("pad_tip"), font(11.0, "semibold"), Color32::from_rgb(222, 212, 216), room - 9.0 - cap_w - 7.0 - 11.0, 2);
        let size = vec2(9.0 + cap_w + 7.0 + tip.size().x + 11.0, tip.size().y.max(cap_w) + 9.0);
        let at = Rect::from_min_size(pos2(right - size.x + aside, r.bottom() - 14.0 - size.y), size);
        let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(at));
        ui.set_clip_rect(r.shrink(1.0).intersect(ui.clip_rect()));
        ui.set_opacity(shows);
        let ui = &ui;
        let p = ui.painter();
        let round = CornerRadius::same(9);
        p.rect_filled(at, round, Color32::from_rgba_unmultiplied(22, 13, 17, 225));
        p.rect_stroke(at, round, Stroke::new(1.0, c::ACCENT.gamma_multiply(0.45)), StrokeKind::Inside);
        // The button, pressed twice: it goes down, and a ring leaves it.
        let mid = pos2(at.left() + 9.0 + cap_w / 2.0, at.center().y);
        let down = 1.0 - 0.14 * (press * std::f32::consts::PI).sin();
        if press > 0.0 {
            p.circle_stroke(mid, cap_w / 2.0 + 4.0 * press, Stroke::new(1.5, c::ACCENT.gamma_multiply(1.0 - press)));
        }
        let make = self.pad.shown().map_or(Make::PlayStation, |pad| pad.model.make());
        pad_cap(ui, pos2(mid.x - cap_w / 2.0 * down, mid.y), make, Key::Home, CAP * down);
        p.galley(pos2(at.left() + 9.0 + cap_w + 7.0, at.center().y - tip.size().y / 2.0), tip, c::TEXT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_comes_once_stays_a_while_and_asks_for_frames_only_as_it_moves() {
        let mut t = 0.0;
        let (mut frames, mut whole) = (0, 0.0);
        while let (at, Some(next)) = passing(t) {
            if let Some((aside, shows, press)) = at {
                assert!((0.0..=40.0).contains(&aside) && (0.0..=1.0).contains(&shows) && (0.0..=1.0).contains(&press));
                whole += if shows == 1.0 { next } else { 0.0 };
            }
            frames += 1;
            t += if next > 0.0 { next + 1e-6 } else { 1.0 / 60.0 };
        }
        // Some 2 s of movement in 7, and most of the stay without a frame.
        assert!((80..180).contains(&frames) && whole > 3.0, "{frames} {whole}");
        assert!((6.0..8.0).contains(&t), "{t}");
        assert_eq!(passing(t + 60.0), (None, None));
    }
}
