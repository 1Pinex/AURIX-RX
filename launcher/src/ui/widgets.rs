//! The controls every page draws with: buttons, switches, segmented choices, rows, marks. What
//! moves does so for a tenth of a second or two and then rests: nothing is drawn again while
//! nothing changes.

use super::*;

/// `to`, reached from the last value over `secs`.
pub fn ease(ui: &egui::Ui, id: egui::Id, to: f32, secs: f32) -> f32 {
    ui.ctx().animate_value_with_time(id, to, secs)
}

/// 0 to 1 as `on` turns true.
pub fn fade(ui: &egui::Ui, id: egui::Id, on: bool) -> f32 {
    ui.ctx().animate_bool_with_time(id, on, 0.12)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    a.lerp_to_gamma(b, t.clamp(0.0, 1.0))
}

pub fn paint_text(ui: &egui::Ui, pos: egui::Pos2, anchor: Align2, s: &str, font: FontId, color: Color32) -> Rect {
    ui.painter().text(pos, anchor, s, font, color)
}

/// One line of text cut with "…" at `room`, its top left at `pos`.
pub fn paint_cut(ui: &egui::Ui, pos: egui::Pos2, s: &str, font: FontId, color: Color32, room: f32) -> Rect {
    let mut job = egui::text::LayoutJob::simple_singleline(s.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(room.max(0.0));
    let g = ui.painter().layout_job(job);
    let r = Rect::from_min_size(pos, g.size());
    ui.painter().galley(pos, g, color);
    r
}

pub fn text_w(ui: &egui::Ui, s: &str, font: FontId) -> f32 {
    ui.painter().layout_no_wrap(s.to_owned(), font, c::TEXT).size().x
}

/// A section's title over its rows.
pub fn head(ui: &mut egui::Ui, s: &str, first: bool) {
    ui.add_space(if first { 2.0 } else { 28.0 });
    ui.label(RichText::new(s).font(head_font(15.0)).color(c::TEXT));
    ui.add_space(6.0);
    let y = ui.cursor().top();
    ui.painter().hline(ui.max_rect().x_range(), y, Stroke::new(1.0, c::LINE));
    ui.add_space(1.0);
}

/// What a row carries besides its control.
#[derive(Default)]
pub struct Extra {
    /// The "new" tag's word, on what the last update brought.
    pub new: Option<&'static str>,
    /// The choice is not its default: the arrow that puts it back, with this tip.
    pub reset: Option<String>,
}

/// A row: the name and its note on the left, the control on the right (under them where both do
/// not fit side by side), a hairline under it. Its place, and whether its arrow was clicked.
pub fn row(ui: &mut egui::Ui, title: &str, note: &str, enabled: bool, extra: &Extra, control: impl FnOnce(&mut egui::Ui)) -> (Rect, bool) {
    let mut back = false;
    // The control's width, as it was the last time.
    let id = ui.scope_id().with(("row", title));
    let wide = ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(0.0);
    let tag = extra.new.map_or(0.0, |w| text_w(ui, w, font(10.5, "head")) + 22.0);
    let words = (text_w(ui, title, title_font()) + tag).max(if note.is_empty() { 0.0 } else { 200.0 });
    let stacked = wide + words + 32.0 > ui.available_width();
    let r = egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(2, 11))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(38.0);
            let says = |ui: &mut egui::Ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    if note.is_empty() && !stacked {
                        // A name alone, level with the control.
                        ui.add_space(8.0);
                    }
                    ui.horizontal(|ui| {
                        ui.spacing_mut().interact_size.y = 18.0;
                        ui.label(RichText::new(title).font(title_font()).color(if enabled { c::TEXT } else { c::SUBTLE }));
                        if let Some(word) = extra.new {
                            new_tag(ui, word);
                        }
                    });
                    if !note.is_empty() {
                        ui.add(egui::Label::new(RichText::new(note).font(desc()).color(c::NOTE)).wrap());
                    }
                });
            };
            let does = |ui: &mut egui::Ui| {
                let r = ui.add_enabled_ui(enabled, control).response.rect;
                let mut w = r.width();
                if let Some(tip) = &extra.reset {
                    ui.add_space(2.0);
                    back = icon_button(ui, "\u{E7A7}", 26.0).on_hover_text(tip.as_str()).clicked();
                    w += 36.0;
                }
                w
            };
            let w = if stacked {
                says(ui);
                ui.add_space(8.0);
                ui.horizontal(does).inner
            } else {
                egui::Sides::new().shrink_left().spacing(28.0).show(ui, says, does).1
            };
            if (w - wide).abs() > 0.5 {
                ui.data_mut(|d| d.insert_temp(id, w));
                ui.ctx().request_repaint();
            }
        })
        .response
        .rect;
    ui.painter().hline(ui.max_rect().x_range(), r.bottom() + 0.5, Stroke::new(1.0, c::LINE));
    ui.add_space(1.0);
    (r, back)
}

/// A row with nothing more than its control.
pub fn card(ui: &mut egui::Ui, title: &str, note: &str, enabled: bool, control: impl FnOnce(&mut egui::Ui)) {
    row(ui, title, note, enabled, &Extra::default(), control);
}

/// The red tag beside the name of something an update brought.
pub fn new_tag(ui: &mut egui::Ui, word: &str) {
    let g = ui.painter().layout_no_wrap(word.to_owned(), font(10.5, "head"), c::ACCENT_FG);
    let (r, _) = ui.allocate_exact_size(vec2(g.size().x + 12.0, 16.0), Sense::hover());
    ui.painter().rect_filled(r, CornerRadius::same(8), c::ACCENT);
    ui.painter().galley(r.center() - g.size() / 2.0, g, c::ACCENT_FG);
}

/// The red mark with a count, its right edge at `right`. Its width grows in when it appears.
pub fn badge(ui: &egui::Ui, id: egui::Id, right: egui::Pos2, count: usize) {
    let t = ui.ctx().animate_bool_with_time(id, count > 0, 0.18);
    if t <= 0.0 || count == 0 {
        return;
    }
    let s = if count > 99 { "99+".to_owned() } else { count.to_string() };
    let g = ui.painter().layout_no_wrap(s, font(11.0, "head"), c::ACCENT_FG);
    let (w, h) = ((g.size().x + 12.0).max(18.0), 18.0);
    let full = Rect::from_min_max(pos2(right.x - w, right.y - h / 2.0), pos2(right.x, right.y + h / 2.0));
    let r = Rect::from_center_size(full.center(), full.size() * (0.6 + 0.4 * t));
    ui.painter().rect_filled(r, CornerRadius::same(9), c::ACCENT.gamma_multiply(t));
    ui.painter().galley_with_override_text_color(full.center() - g.size() / 2.0, g, c::ACCENT_FG.gamma_multiply(t));
}

/// An on/off switch (42 x 24); true when it changed.
pub fn toggle(ui: &mut egui::Ui, value: &mut bool) -> bool {
    let enabled = ui.is_enabled();
    let (rect, resp) = ui.allocate_exact_size(vec2(42.0, 32.0), Sense::click());
    let mut changed = false;
    if resp.clicked() {
        *value = !*value;
        changed = true;
    }
    let sw = Rect::from_center_size(rect.center(), vec2(42.0, 24.0));
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    switch_track(ui, resp.id, sw, *value, enabled, resp.hovered());
    if resp.has_focus() {
        ui.painter().rect_stroke(sw.expand(3.0), CornerRadius::same(15), Stroke::new(2.0, c::ACCENT), StrokeKind::Outside);
    }
    changed
}

/// The switch itself: the accent's track and a white knob when on, a raised track when off.
pub fn switch_track(ui: &egui::Ui, id: egui::Id, sw: Rect, on: bool, enabled: bool, hover: bool) {
    let t = ui.ctx().animate_bool_with_time(id.with("on"), on, 0.14);
    let h = fade(ui, id.with("hover"), hover && enabled);
    let p = ui.painter();
    let (track, knob) = if enabled {
        (mix(mix(c::RAISE_HI, Color32::from_rgb(58, 58, 66), h), mix(c::ACCENT, c::ACCENT_HOVER, h), t), mix(mix(c::MUTED, c::TEXT, h), c::WHITE, t))
    } else {
        (c::RAISE, c::SUBTLE)
    };
    p.rect_filled(sw, CornerRadius::same(12), track);
    let d = 18.0;
    let x = egui::lerp(sw.left() + 3.0 + d / 2.0..=sw.right() - 3.0 - d / 2.0, t);
    p.circle_filled(pos2(x, sw.center().y + 0.6), d / 2.0, Color32::from_black_alpha(60));
    p.circle_filled(pos2(x, sw.center().y), d / 2.0, knob);
}

/// A list of choices (`width` wide); true when it changed.
pub fn picker(ui: &mut egui::Ui, id: &str, values: &[String], labels: &[String], current: &mut String, width: f32) -> bool {
    picker_open(ui, id, values, labels, current, width, false).0
}

/// [`picker`], and whether its list is open; `ask` opens it.
pub fn picker_open(ui: &mut egui::Ui, id: &str, values: &[String], labels: &[String], current: &mut String, width: f32, ask: bool) -> (bool, bool) {
    let index = values.iter().position(|v| v == current).unwrap_or(0);
    let shown = labels.get(index).cloned().unwrap_or_default();
    let mut picked = index;
    let shown = egui::ComboBox::from_id_salt(id).width(width).height(420.0).selected_text(RichText::new(shown).font(strong()).color(c::TEXT)).show_ui(ui, |ui| {
        ui.spacing_mut().button_padding = vec2(10.0, 7.0);
        for (i, l) in labels.iter().enumerate() {
            let r = ui.selectable_value(&mut picked, i, RichText::new(l).font(body()));
            // (By a pad or the arrows, a long list follows.)
            if r.gained_focus() {
                r.scroll_to_me(None);
            }
            if i == index {
                super::pad_nav::starts_here(ui, r.id);
            }
        }
    });
    let open = shown.inner.is_some();
    if ask {
        egui::Popup::open_id(ui.ctx(), shown.response.id.with("popup"));
    }
    if (picked != index || values.get(index) != Some(current)) && picked < values.len() {
        *current = values[picked].clone();
        return (true, open);
    }
    (false, open)
}

/// A row of PLAY's menu: a glyph, a name and a line under it.
pub fn menu_row(ui: &mut egui::Ui, glyph: &str, title: &str, note: &str) -> egui::Response {
    let w = ui.available_width();
    let note_galley = ui.painter().layout(note.to_owned(), small(), c::MUTED, w - 50.0);
    let h = 34.0 + note_galley.size().y;
    let (r, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    let t = fade(ui, resp.id, resp.hovered());
    ui.painter().rect_filled(r, CornerRadius::same(6), c::RAISE_HI.gamma_multiply(t));
    paint_text(ui, pos2(r.left() + 20.0, r.top() + 19.0), Align2::CENTER_CENTER, glyph, icon(15.0), mix(c::MUTED, c::ACCENT, t));
    paint_text(ui, pos2(r.left() + 40.0, r.top() + 9.0), Align2::LEFT_TOP, title, strong(), c::TEXT);
    ui.painter().galley(pos2(r.left() + 40.0, r.top() + 28.0), note_galley, c::MUTED);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A button, filled and borderless: the accent's (`primary`) or a raised one.
pub fn button(ui: &mut egui::Ui, s: &str, primary: bool, min_width: f32, height: f32) -> egui::Response {
    let enabled = ui.is_enabled();
    let f = if primary { head_font(13.5) } else { strong() };
    let galley = ui.painter().layout_no_wrap(s.to_owned(), f, Color32::PLACEHOLDER);
    let w = (galley.size().x + 32.0).max(min_width);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, height), Sense::click());
    let down = resp.is_pointer_button_down_on();
    let h = fade(ui, resp.id, resp.hovered() && enabled);
    let (fill, ink) = match (enabled, primary) {
        (false, _) => (c::RAISE, c::SUBTLE),
        (true, true) => (if down { c::ACCENT_DOWN } else { mix(c::ACCENT, c::ACCENT_HOVER, h) }, c::ACCENT_FG),
        (true, false) => (if down { c::RAISE } else { mix(c::RAISE_HI, Color32::from_rgb(56, 56, 64), h) }, c::TEXT),
    };
    // AURIX 0.4.31: a hand over a button that does something; a soft red halo round the main one
    // and a hairline round the others, lighter on hover.
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let p = ui.painter();
    let body = if down { rect.shrink(1.0) } else { rect };
    if primary && enabled && h > 0.0 {
        p.rect_filled(rect.expand(2.0), CornerRadius::same(10), c::ACCENT.gamma_multiply(0.16 * h));
    }
    p.rect_filled(body, CornerRadius::same(8), fill);
    if !primary {
        p.rect_stroke(body, CornerRadius::same(8), Stroke::new(1.0, if enabled { mix(c::LINE, Color32::from_rgb(70, 70, 80), h) } else { c::LINE_FRAME }), StrokeKind::Inside);
    }
    p.galley(rect.center() - galley.size() / 2.0, galley, ink);
    if primary {
        super::pad_nav::starts_here(ui, resp.id);
    }
    if resp.has_focus() {
        p.rect_stroke(rect.expand(2.0), CornerRadius::same(10), Stroke::new(2.0, c::ACCENT), StrokeKind::Outside);
    }
    resp
}

/// A button that is only its words, with a glyph before them (none: empty).
pub fn quiet_button(ui: &mut egui::Ui, glyph: &str, s: &str, height: f32) -> egui::Response {
    let g = ui.painter().layout_no_wrap(s.to_owned(), strong(), Color32::PLACEHOLDER);
    let lead = if glyph.is_empty() { 0.0 } else { 22.0 };
    let (r, resp) = ui.allocate_exact_size(vec2(g.size().x + lead + 24.0, height), Sense::click());
    let enabled = ui.is_enabled();
    let t = fade(ui, resp.id, resp.hovered() && enabled);
    ui.painter().rect_filled(r, CornerRadius::same(8), c::RAISE.gamma_multiply(t));
    let ink = if enabled { mix(c::MUTED, c::TEXT, t) } else { c::SUBTLE };
    if !glyph.is_empty() {
        paint_text(ui, pos2(r.left() + 19.0, r.center().y), Align2::CENTER_CENTER, glyph, icon(12.0), ink);
    }
    ui.painter().galley(pos2(r.left() + 12.0 + lead, r.center().y - g.size().y / 2.0), g, ink);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A glyph to click (`side` square).
pub fn icon_button(ui: &mut egui::Ui, glyph: &str, side: f32) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(side, side), Sense::click());
    let t = fade(ui, resp.id, resp.hovered());
    ui.painter().rect_filled(r, CornerRadius::same(6), c::RAISE_HI.gamma_multiply(t));
    paint_text(ui, r.center(), Align2::CENTER_CENTER, glyph, icon(12.0), mix(c::NOTE, c::TEXT, t));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// One choice of a [`segmented`] control.
pub struct Seg {
    pub label: String,
    pub picked: bool,
    pub enabled: bool,
    pub tip: String,
    /// A glyph after its label (something to download).
    pub mark: &'static str,
}

impl Seg {
    pub fn new(label: impl Into<String>, picked: bool) -> Seg {
        Seg { label: label.into(), picked, enabled: true, tip: String::new(), mark: "" }
    }
}

/// The width [`segmented`] takes.
pub fn segmented_w(ui: &egui::Ui, items: &[Seg]) -> f32 {
    items.iter().map(|i| seg_w(ui, i)).sum::<f32>() + 6.0 + 2.0 * (items.len().saturating_sub(1)) as f32
}

fn seg_w(ui: &egui::Ui, i: &Seg) -> f32 {
    text_w(ui, &i.label, strong()) + 26.0 + if i.mark.is_empty() { 0.0 } else { 16.0 }
}

/// A few choices side by side in a well, the picked one on the accent, which slides to it. The
/// one clicked, if any.
pub fn segmented(ui: &mut egui::Ui, salt: &str, items: &[Seg]) -> Option<usize> {
    let widths: Vec<f32> = items.iter().map(|i| seg_w(ui, i)).collect();
    let total = segmented_w(ui, items);
    let (outer, _) = ui.allocate_exact_size(vec2(total, 36.0), Sense::hover());
    let on = ui.is_enabled();
    ui.painter().rect_filled(outer, CornerRadius::same(9), c::WELL);
    ui.painter().rect_stroke(outer, CornerRadius::same(9), Stroke::new(1.0, c::LINE_FRAME), StrokeKind::Inside);
    // Each control's own ids (`salt`): rows share their `Ui`'s id, and a repeated id keeps only the
    // last row's button of that place clickable.
    let id = ui.make_persistent_id(("seg", salt));
    let at = |n: usize| 3.0 + widths[..n].iter().sum::<f32>() + 2.0 * n as f32;
    if let Some(n) = items.iter().position(|i| i.picked) {
        let x = ease(ui, id.with("x"), at(n), 0.14);
        let w = ease(ui, id.with("w"), widths[n], 0.14);
        let pill = Rect::from_min_size(pos2(outer.left() + x, outer.top() + 3.0), vec2(w, 30.0));
        ui.painter().rect_filled(pill, CornerRadius::same(6), if on { c::ACCENT } else { c::RAISE_HI });
    }
    let mut clicked = None;
    for (n, i) in items.iter().enumerate() {
        let r = Rect::from_min_size(pos2(outer.left() + at(n), outer.top() + 3.0), vec2(widths[n], 30.0));
        let resp = ui.interact(r, id.with(n), if i.enabled && on { Sense::click() } else { Sense::hover() });
        let t = fade(ui, resp.id, resp.hovered() && i.enabled && on && !i.picked);
        if resp.hovered() && i.enabled && on && !i.picked {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let ink = if i.picked && on {
            c::ACCENT_FG
        } else if !i.enabled || !on {
            c::SUBTLE
        } else {
            mix(c::MUTED, c::TEXT, t)
        };
        if t > 0.0 {
            ui.painter().rect_filled(r, CornerRadius::same(6), c::RAISE.gamma_multiply(t));
        }
        let shift = if i.mark.is_empty() { 0.0 } else { 8.0 };
        let tr = paint_text(ui, r.center() - vec2(shift, 0.0), Align2::CENTER_CENTER, &i.label, strong(), ink);
        if !i.mark.is_empty() {
            paint_text(ui, pos2(tr.right() + 10.0, r.center().y), Align2::CENTER_CENTER, i.mark, icon(11.0), if i.picked { ink } else { c::ACCENT });
        }
        let resp = if i.tip.is_empty() { resp } else { resp.on_hover_text(i.tip.as_str()) };
        if resp.clicked() {
            clicked = Some(n);
        }
    }
    clicked
}

/// A note in a tinted box (`warn`: the warning's colour and glyph).
pub fn banner(ui: &mut egui::Ui, s: &str, warn: bool) {
    ui.add_space(10.0);
    let (tint, mark, color) = if warn { (c::WARN_SOFT, "\u{E7BA}", c::WARN) } else { (c::RAISE, "\u{E946}", c::MUTED) };
    egui::Frame::new().fill(tint).corner_radius(CornerRadius::same(8)).inner_margin(egui::Margin { left: 42, right: 16, top: 11, bottom: 11 }).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.add(egui::Label::new(RichText::new(s).font(desc()).color(if warn { c::TEXT } else { c::MUTED })).wrap());
        let r = ui.min_rect();
        paint_text(ui, pos2(r.left() - 22.0, r.top() + 8.0), Align2::CENTER_CENTER, mark, icon(14.0), color);
    });
    ui.add_space(4.0);
}

/// A dot of a state's colour, with a soft ring around it.
pub fn status_dot(ui: &egui::Ui, at: egui::Pos2, color: Color32) {
    ui.painter().circle_filled(at, 7.0, color.gamma_multiply(0.18));
    ui.painter().circle_filled(at, 4.0, color);
}

/// A thin bar: its track, and what is full of it (`from` to `to`, 0 to 1).
pub fn bar(ui: &egui::Ui, r: Rect, from: f32, to: f32, color: Color32) {
    let cr = CornerRadius::same((r.height() / 2.0).min(12.0) as u8);
    ui.painter().rect_filled(r, cr, c::WELL);
    let (a, b) = (from.clamp(0.0, 1.0), to.clamp(0.0, 1.0));
    if b > a {
        let full = Rect::from_min_max(pos2(r.left() + r.width() * a, r.top()), pos2((r.left() + r.width() * b).max(r.left() + r.width() * a + r.height()), r.bottom()));
        ui.painter().rect_filled(full.intersect(r), cr, color);
    }
}

/// A bar of work under way: how much is done, or, where that is not known, a piece that goes along.
pub fn work_bar(ui: &egui::Ui, r: Rect, part: Option<f32>) {
    match part {
        Some(t) => bar(ui, r, 0.0, t, c::ACCENT),
        None => {
            let at = (ui.input(|i| i.time) as f32 * 0.55).fract() * 1.3 - 0.3;
            bar(ui, r, at.max(0.0), (at + 0.3).min(1.0), c::ACCENT);
        }
    }
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
}

/// The frame rates of the last windows as a line.
pub fn sparkline(ui: &egui::Ui, r: Rect, values: &[f32], color: Color32) {
    if values.len() < 2 {
        return;
    }
    let max = values.iter().copied().fold(1.0f32, f32::max) * 1.15;
    let step = r.width() / (values.len() - 1) as f32;
    let pts: Vec<egui::Pos2> = values.iter().enumerate().map(|(n, v)| pos2(r.left() + step * n as f32, r.bottom() - r.height() * (v / max).clamp(0.0, 1.0))).collect();
    ui.painter().add(egui::Shape::line(pts, Stroke::new(1.6, color)));
}

/// The part done of a download's line ("12.3 / 95.0 MB"), where it says it.
pub fn part_of(progress: &str) -> Option<f32> {
    let mut sides = progress.rsplit_once('/').map(|(a, b)| [a, b])?.into_iter().map(|s| {
        let s = s.trim().trim_end_matches(|ch: char| ch.is_alphabetic() || ch.is_whitespace());
        s.rsplit(|ch: char| !ch.is_ascii_digit() && ch != '.').next().and_then(|n| n.parse::<f32>().ok())
    });
    let (a, b) = (sides.next()??, sides.next()??);
    (b > 0.0).then(|| (a / b).clamp(0.0, 1.0))
}

/// `s` as a search compares it: lower case, no accents.
pub fn plain(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|ch| match ch {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            _ => ch,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_downloads_line_gives_its_part() {
        assert_eq!(part_of("50.0 / 100.0 MB"), Some(0.5));
        assert_eq!(part_of("xess.zip 10.0 / 40.0 MB"), Some(0.25));
        assert_eq!(part_of("12.0 MB"), None);
        assert_eq!(part_of(""), None);
    }

    #[test]
    fn a_search_ignores_case_and_accents() {
        assert_eq!(plain("Geração de Quadros"), "geracao de quadros");
    }
}
