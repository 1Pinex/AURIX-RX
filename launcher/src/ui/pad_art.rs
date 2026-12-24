//! AURIX 0.4.32: the pads drawn: a DualShock 4, a DualSense and an Xbox pad, each from its own outline (nothing loaded),
//! what is pressed lit and the sticks where they are; their buttons, as the lines of hints show them; and the battery,
//! in a colour for each of its phases.

use super::widgets::*;
use super::*;
use crate::pad::{self, Battery, Charge, Key, Make, Model, Phase, Shown};

/// The colours of a pad's four buttons: below, right, left, above.
pub(super) const fn four(make: Make) -> [Color32; 4] {
    match make {
        Make::PlayStation => [Color32::from_rgb(118, 164, 255), Color32::from_rgb(255, 104, 116), Color32::from_rgb(236, 142, 220), Color32::from_rgb(88, 220, 176)],
        Make::Xbox => [Color32::from_rgb(112, 208, 84), Color32::from_rgb(244, 84, 76), Color32::from_rgb(76, 152, 255), Color32::from_rgb(250, 200, 60)],
    }
}

/// Which drawing a pad has.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Body {
    Ds4,
    Sense,
    Xbox,
    Xbox360,
}

impl Body {
    pub(super) fn of(model: Model) -> Body {
        match model {
            Model::DualShock4 => Body::Ds4,
            Model::DualSense | Model::DualSenseEdge => Body::Sense,
            Model::Xbox360 => Body::Xbox360,
            _ => Body::Xbox,
        }
    }
}

/// A drawing's measure: from its middle at the top, in the pads' own millimetres, twice this wide.
const HALF: f32 = 88.0;
const TALL: f32 = 116.0;
/// Room above for what stands over a pad's top edge.
const ABOVE: f32 = 6.0;

pub(super) type P = [f32; 2];

/// A line being drawn, of straight parts and curves.
struct Path(Vec<P>);

impl Path {
    fn from(p: P) -> Path {
        Path(vec![p])
    }

    fn line(mut self, p: P) -> Path {
        self.0.push(p);
        self
    }

    /// A curve to `d`, `b` and `c` pulling it.
    fn curve(mut self, b: P, c: P, d: P) -> Path {
        let a = self.0[self.0.len() - 1];
        for n in 1..=18 {
            let t = n as f32 / 18.0;
            let u = 1.0 - t;
            self.0.push([0, 1].map(|i| u * u * u * a[i] + 3.0 * u * u * t * b[i] + 3.0 * u * t * t * c[i] + t * t * t * d[i]));
        }
        self
    }

    /// The right half, from the middle to the middle: with its left.
    fn both(mut self) -> Vec<P> {
        let left: Vec<P> = self.0.iter().rev().map(|[x, y]| [-x, *y]).collect();
        self.0.extend(left);
        self.0
    }
}

fn oval(mid: P, wide: f32, tall: f32) -> Vec<P> {
    (0..64).map(|n| std::f32::consts::TAU * n as f32 / 64.0).map(|a| [mid[0] + wide * a.cos(), mid[1] + tall * a.sin()]).collect()
}

/// A rectangle with round corners.
fn block(mid: P, wide: f32, tall: f32, round: f32) -> Vec<P> {
    let mut all = Vec::new();
    for (n, [sx, sy]) in [[1.0f32, 1.0f32], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]].into_iter().enumerate() {
        for k in 0..=8 {
            let a = std::f32::consts::FRAC_PI_2 * (n as f32 + k as f32 / 8.0);
            all.push([mid[0] + sx * (wide / 2.0 - round) + round * a.cos(), mid[1] + sy * (tall / 2.0 - round) + round * a.sin()]);
        }
    }
    all
}

/// The cross: `arm` long, `thick` half as wide.
fn cross(mid: P, arm: f32, thick: f32) -> Vec<P> {
    let (a, t) = (arm, thick);
    [[-t, -a], [t, -a], [t, -t], [a, -t], [a, t], [t, t], [t, a], [-t, a], [-t, t], [-a, t], [-a, -t], [-t, -t]].map(|[x, y]| [mid[0] + x, mid[1] + y]).to_vec()
}

/// Where the parts are.
struct Places {
    sticks: [P; 2],
    stick: f32,
    cross: P,
    four: P,
    apart: f32,
    button: f32,
    home: P,
    /// View and Start.
    small: [P; 2],
}

const fn places(body: Body) -> Places {
    match body {
        Body::Ds4 => Places { sticks: [[-26.5, 56.0], [26.5, 56.0]], stick: 11.5, cross: [-52.5, 33.5], four: [52.5, 33.5], apart: 11.2, button: 5.4, home: [0.0, 58.5], small: [[-34.5, 16.5], [34.5, 16.5]] },
        Body::Sense => Places { sticks: [[-26.0, 59.0], [26.0, 59.0]], stick: 11.8, cross: [-52.0, 35.0], four: [52.0, 35.0], apart: 11.2, button: 5.3, home: [0.0, 60.0], small: [[-36.0, 16.0], [36.0, 16.0]] },
        Body::Xbox | Body::Xbox360 => Places { sticks: [[-45.0, 32.0], [22.5, 57.0]], stick: 11.5, cross: [-22.5, 57.0], four: [45.0, 32.0], apart: 10.6, button: 5.5, home: [0.0, 15.5], small: [[-11.0, 32.0], [11.0, 32.0]] },
    }
}

/// An outline and its colour, from its top to its foot.
pub(super) type Fill = (Vec<P>, [Color32; 2]);

const fn grey(v: u8) -> Color32 {
    Color32::from_rgb(v, v, v.saturating_add(v / 24 + 3))
}

/// The outline of a pad's shell; `more` its shoulders, which stand over it.
fn shell(body: Body) -> (Vec<P>, Vec<P>) {
    match body {
        Body::Ds4 => (
            Path::from([0.0, 7.0])
                .line([30.0, 7.0])
                .curve([33.0, 7.0], [34.0, 5.0], [38.0, 4.4])
                .curve([48.0, 3.2], [58.0, 3.2], [65.0, 5.0])
                .curve([71.0, 7.0], [74.0, 13.0], [75.5, 20.0])
                .curve([79.0, 38.0], [85.0, 66.0], [83.0, 88.0])
                .curve([82.0, 98.0], [75.0, 103.0], [68.0, 101.5])
                .curve([59.0, 99.0], [56.0, 88.0], [51.5, 79.0])
                .curve([48.5, 73.0], [44.0, 70.5], [38.0, 70.5])
                .line([0.0, 70.5])
                .both(),
            Path::from([40.0, 6.0]).curve([41.0, -1.5], [46.0, -2.6], [54.0, -2.4]).curve([63.0, -2.2], [66.0, 1.0], [67.0, 7.0]).0,
        ),
        Body::Sense => (
            Path::from([0.0, 4.6])
                .line([32.0, 4.6])
                .curve([40.0, 4.4], [52.0, 2.6], [61.0, 4.6])
                .curve([70.0, 7.0], [73.5, 14.0], [75.5, 23.0])
                .curve([79.5, 41.0], [86.0, 68.0], [84.5, 91.0])
                .curve([83.5, 102.0], [76.0, 107.0], [68.5, 105.0])
                .curve([60.0, 102.5], [57.0, 92.0], [52.0, 83.5])
                .curve([48.0, 77.5], [43.0, 75.0], [36.0, 75.0])
                .line([0.0, 75.0])
                .both(),
            Path::from([41.0, 6.0]).curve([42.0, -2.0], [47.0, -3.4], [55.0, -3.0]).curve([64.0, -2.6], [67.0, 1.5], [68.0, 9.0]).0,
        ),
        Body::Xbox | Body::Xbox360 => (
            Path::from([0.0, 5.0])
                .line([15.0, 5.0])
                .curve([24.0, 5.0], [28.0, 6.6], [35.0, 7.6])
                .curve([46.0, 8.6], [56.0, 9.0], [62.0, 15.0])
                .curve([70.0, 24.0], [77.0, 47.0], [80.0, 66.0])
                .curve([82.5, 82.0], [82.0, 95.0], [75.0, 99.5])
                .curve([67.0, 104.0], [58.0, 95.0], [50.0, 86.0])
                .curve([45.0, 80.5], [40.0, 78.0], [32.0, 78.0])
                .line([0.0, 78.0])
                .both(),
            Path::from([19.0, 6.4]).curve([20.0, -1.0], [28.0, -2.0], [38.0, -0.4]).curve([52.0, 2.0], [59.0, 6.0], [62.0, 16.0]).line([40.0, 12.0]).0,
        ),
    }
}

/// A pad without what moves or lights, from back to front.
fn fills(body: Body) -> Vec<Fill> {
    let at = places(body);
    let (outline, shoulder) = shell(body);
    let (skin, edge, deep, part) = match body {
        Body::Ds4 => ([grey(66), grey(34)], [grey(112), grey(52)], [grey(24), grey(18)], [grey(58), grey(40)]),
        Body::Sense => ([grey(246), grey(202)], [grey(255), grey(160)], [grey(30), grey(18)], [grey(228), grey(196)]),
        Body::Xbox => ([grey(62), grey(32)], [grey(110), grey(48)], [grey(22), grey(16)], [grey(54), grey(36)]),
        Body::Xbox360 => ([grey(232), grey(186)], [grey(252), grey(150)], [grey(48), grey(34)], [grey(210), grey(180)]),
    };
    let mirrored = |p: &[P]| p.iter().map(|[x, y]| [-x, *y]).collect::<Vec<_>>();
    // Smaller about its own middle: what the edge leaves.
    let inner = |all: &[P], by: f32| {
        let n = all.len();
        (0..n)
            .map(|i| {
                let (a, b) = (all[(i + n - 1) % n], all[(i + 1) % n]);
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let long = dx.hypot(dy).max(1.0e-4);
                [all[i][0] - dy / long * by, all[i][1] + dx / long * by]
            })
            .collect::<Vec<_>>()
    };
    let mut all: Vec<Fill> = Vec::new();
    let tops = if body == Body::Sense || body == Body::Xbox360 { [grey(188), grey(130)] } else { [grey(52), grey(26)] };
    all.push((mirrored(&shoulder), tops));
    all.push((shoulder, tops));
    all.push((outline.clone(), edge));
    all.push((inner(&outline, 0.9), skin));
    let well = |all: &mut Vec<Fill>, mid: P, r: f32| {
        all.push((oval(mid, r + 1.1, r + 1.1), [edge[1], edge[0]]));
        all.push((oval(mid, r, r), deep));
    };
    match body {
        Body::Ds4 => {
            // The plate between the sticks, the touch pad and the speaker's holes.
            all.push((Path::from([0.0, 46.0]).line([24.0, 46.0]).curve([42.0, 45.0], [43.0, 69.6], [27.0, 69.6]).line([0.0, 69.6]).both(), [grey(30), grey(22)]));
            all.push((block([0.0, 25.5], 57.0, 34.0, 4.0), [grey(96), grey(48)]));
            all.push((block([0.0, 25.5], 55.8, 32.8, 3.6), [grey(44), grey(30)]));
            for row in 0..3 {
                for hole in 0..5 {
                    all.push((oval([(hole as f32 - 2.0) * 3.2, 46.6 + row as f32 * 2.2], 0.55, 0.55), [grey(8); 2]));
                }
            }
        }
        Body::Sense => {
            // The dark middle, under the touch pad and round the sticks.
            let middle = Path::from([0.0, 38.0]).line([29.5, 38.0]).curve([33.0, 42.0], [40.0, 45.0], [42.5, 53.0]).curve([45.0, 63.0], [41.0, 74.2], [30.0, 74.4]).line([0.0, 74.4]);
            all.push((middle.both(), [grey(44), grey(20)]));
            let touch = |by: f32| Path::from([0.0, 5.2 + by]).line([31.0 - by, 5.2 + by]).curve([33.6 - by, 5.4 + by], [33.0 - by, 12.0], [32.0 - by, 20.0]).curve([31.0 - by, 30.0], [30.0 - by, 40.4 - by], [24.0, 41.4 - by]).line([0.0, 41.4 - by]).both();
            all.push((touch(-0.7), [grey(120), grey(70)]));
            all.push((touch(0.0), [grey(250), grey(214)]));
            for hole in 0..7 {
                all.push((block([(hole as f32 - 3.0) * 2.8, 47.0], 1.3, 3.0, 0.6), [grey(8); 2]));
            }
        }
        Body::Xbox | Body::Xbox360 => {
            // The bridge that the middle button is on.
            all.push((Path::from([0.0, 5.4]).line([15.0, 5.4]).curve([19.0, 6.0], [17.0, 24.0], [9.0, 25.4]).line([0.0, 25.6]).both(), if body == Body::Xbox { [grey(30), grey(20)] } else { [grey(222), grey(188)] }));
            // Its cross stands on a round plate.
            well(&mut all, at.cross, 13.2);
        }
    }
    // The cross.
    match body {
        Body::Ds4 | Body::Sense => {
            // Four keys, each pointing to the middle.
            for (dx, dy) in [(0.0f32, -1.0f32), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)] {
                let turn = |[x, y]: P| [at.cross[0] + x * -dy - y * dx, at.cross[1] + x * dx - y * dy];
                let key = |g: f32| [[-4.1 - g, 14.4 + g], [4.1 + g, 14.4 + g], [4.1 + g, 7.0 - g], [0.0, 3.2 - g * 1.5], [-4.1 - g, 7.0 - g]].map(turn).to_vec();
                all.push((key(0.8), if body == Body::Sense { [grey(150), grey(172)] } else { [grey(18), grey(22)] }));
                all.push((key(0.0), if body == Body::Sense { [grey(255), grey(226)] } else { [grey(74), grey(50)] }));
            }
        }
        Body::Xbox | Body::Xbox360 => {
            all.push((cross(at.cross, 10.6, 3.7), [grey(96), grey(56)]));
            all.push((cross(at.cross, 9.9, 3.0), [grey(64), grey(40)]));
        }
    }
    // The four buttons, and the small ones.
    for [dx, dy] in [[0.0, 1.0], [1.0, 0.0], [-1.0, 0.0], [0.0, -1.0]] {
        let mid = [at.four[0] + dx * at.apart, at.four[1] + dy * at.apart];
        let (rim, face) = match body {
            Body::Sense => ([grey(150), grey(172)], [grey(255), grey(228)]),
            Body::Xbox360 => ([grey(120), grey(150)], [grey(60), grey(36)]),
            _ => ([grey(16), grey(20)], [grey(60), grey(36)]),
        };
        all.push((oval(mid, at.button + 0.8, at.button + 0.8), rim));
        all.push((oval(mid, at.button, at.button), face));
    }
    for mid in at.small {
        let (wide, tall) = if at.home[1] > 40.0 { (3.4, 7.6) } else { (6.6, 6.6) };
        all.push((block(mid, wide + 1.2, tall + 1.2, wide.min(tall) / 2.0), [part[1], part[0]]));
        all.push((block(mid, wide, tall, wide.min(tall) / 2.0 - 0.2), if body == Body::Sense { [grey(170), grey(140)] } else { [grey(84), grey(58)] }));
    }
    // Where the sticks stand.
    for mid in at.sticks {
        well(&mut all, mid, at.stick + 2.2);
    }
    // The middle one.
    match body {
        Body::Ds4 => {
            all.push((oval(at.home, 4.4, 4.4), [grey(14), grey(20)]));
            all.push((oval(at.home, 3.7, 3.7), [grey(92), grey(60)]));
        }
        Body::Sense => {
            all.push((block(at.home, 10.0, 6.4, 3.0), [grey(12), grey(16)]));
            all.push((block(at.home, 9.0, 5.4, 2.6), [grey(86), grey(54)]));
        }
        Body::Xbox | Body::Xbox360 => {
            all.push((oval(at.home, 7.2, 7.2), [grey(255), grey(190)]));
            all.push((oval(at.home, 6.2, 6.2), [grey(58), grey(30)]));
            // The four leaves of light between the arms of its X.
            for turn in 0..4 {
                let a = std::f32::consts::FRAC_PI_2 * turn as f32;
                let (sin, cos) = a.sin_cos();
                let leaf = [[-3.0, -4.6], [0.0, -5.4], [3.0, -4.6], [0.0, -1.5]].map(|[x, y]: P| [at.home[0] + x * cos - y * sin, at.home[1] + x * sin + y * cos]);
                all.push((leaf.to_vec(), [grey(250), grey(226)]));
            }
        }
    }
    all
}

/// Outlines drawn one over the other, `[wide, tall]` pixels of `unit` each from `from` on: each outline's part of every
/// pixel, by five lines across it.
pub(super) fn raster(fills: &[Fill], from: P, unit: P, [wide, tall]: [usize; 2]) -> egui::ColorImage {
    const LINES: usize = 5;
    let mut px = vec![[0.0f32; 4]; wide * tall];
    let mut part = vec![0.0f32; wide];
    for (points, inks) in fills {
        let (top, foot) = points.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p[1]), b.max(p[1])));
        let row = |y: f32| ((y - from[1]) / unit[1]).clamp(0.0, tall as f32);
        for y in row(top).floor() as usize..row(foot).ceil() as usize {
            part.fill(0.0);
            for line in 0..LINES {
                let at = (y as f32 + (line as f32 + 0.5) / LINES as f32) * unit[1] + from[1];
                // Where the outline crosses the line, in pixels.
                let mut cuts: Vec<f32> = Vec::new();
                for (n, a) in points.iter().enumerate() {
                    let b = points[(n + 1) % points.len()];
                    if (a[1] <= at) != (b[1] <= at) {
                        cuts.push((a[0] + (at - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) - from[0]) / unit[0]);
                    }
                }
                cuts.sort_by(f32::total_cmp);
                for pair in cuts.chunks_exact(2) {
                    let (from, to) = (pair[0].max(0.0), pair[1].min(wide as f32));
                    for (x, p) in part.iter_mut().enumerate().take(to.ceil().max(0.0) as usize).skip(from as usize) {
                        *p += ((x as f32 + 1.0).min(to) - (x as f32).max(from)).max(0.0) / LINES as f32;
                    }
                }
            }
            let k = ((y as f32 + 0.5) * unit[1] + from[1] - top) / (foot - top).max(0.01);
            let ink = mix(inks[0], inks[1], k.clamp(0.0, 1.0)).to_array().map(f32::from);
            for (p, k) in px[y * wide..].iter_mut().zip(&part).filter(|(_, k)| **k > 0.0) {
                for n in 0..4 {
                    p[n] = ink[n] * k + p[n] * (1.0 - k);
                }
            }
        }
    }
    let ink = |p: [f32; 4]| {
        let [r, g, b, a] = p.map(|v| v.round().clamp(0.0, 255.0) as u8);
        Color32::from_rgba_premultiplied(r, g, b, a)
    };
    egui::ColorImage::new([wide, tall], px.into_iter().map(ink).collect())
}

fn picture(body: Body, wide: usize) -> egui::ColorImage {
    let unit = HALF * 2.0 / wide as f32;
    raster(&fills(body), [-HALF, -ABOVE], [unit; 2], [wide, (TALL / unit).ceil() as usize])
}

/// The drawings made, each for its size.
#[derive(Default)]
pub(super) struct Pictures(Vec<((Body, usize), egui::TextureHandle)>);

impl Pictures {
    fn of(&mut self, ctx: &egui::Context, body: Body, width: f32) -> egui::TextureId {
        let wide = ((width * ctx.pixels_per_point()).round() as usize).clamp(16, 1400);
        if let Some((_, t)) = self.0.iter().find(|(k, _)| *k == (body, wide)) {
            return t.id();
        }
        if self.0.len() >= 8 {
            drop(self.0.remove(0));
        }
        let t = ctx.load_texture("aurix_pad", picture(body, wide), egui::TextureOptions::LINEAR);
        let id = t.id();
        self.0.push(((body, wide), t));
        id
    }

    /// The pad `shown`, `width` wide around `mid`: what it holds is lit, `tone` its light.
    pub(super) fn pad(&mut self, ui: &egui::Ui, mid: egui::Pos2, width: f32, shown: &Shown, tone: Color32) {
        let body = Body::of(shown.model);
        let (at, k) = (places(body), width / (HALF * 2.0));
        let p = ui.painter();
        let o = pos2(mid.x, mid.y - TALL * k / 2.0 + ABOVE * k);
        let to = |[x, y]: P| o + vec2(x, y) * k;
        let holds = |bit: u16| shown.held & bit != 0;
        // The triggers and shoulders are behind the pad.
        let (_, shoulder) = shell(body);
        let lit = |p: &egui::Painter, left: bool, up: f32, ink: Color32| {
            let shape = shoulder.iter().map(|[x, y]| to([if left { -x } else { *x }, *y - up])).collect::<Vec<_>>();
            let mid = shape.iter().fold(egui::Vec2::ZERO, |all, p| all + p.to_vec2()) / shape.len() as f32;
            soft_light(p, mid.to_pos2(), 30.0 * k, ink.gamma_multiply(0.7));
            p.add(egui::Shape::convex_polygon(shape, ink, Stroke::NONE));
        };
        for (bit, left, up) in [(pad::LT, true, 4.0), (pad::RT, false, 4.0)] {
            if holds(bit) {
                lit(p, left, up, tone);
            }
        }
        let id = self.of(p.ctx(), body, width);
        p.image(id, Rect::from_min_size(pos2(mid.x - width / 2.0, mid.y - TALL * k / 2.0), vec2(width, TALL * k)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        for (bit, left) in [(pad::LB, true), (pad::RB, false)] {
            if holds(bit) {
                let clip = Rect::from_min_max(to([-HALF, -8.0]), to([HALF, if at.home[1] < 40.0 { 6.4 } else { 4.6 }]));
                lit(&p.with_clip_rect(clip), left, 0.0, mix(tone, c::WHITE, 0.35));
            }
        }
        // Its light: over the touch pad, or along its sides.
        match body {
            Body::Ds4 => {
                soft_light(p, to([0.0, 9.0]), 34.0 * k, tone.gamma_multiply(0.45));
                p.rect_filled(Rect::from_center_size(to([0.0, 9.6]), vec2(40.0, 1.3) * k), CornerRadius::same(1), mix(tone, c::WHITE, 0.25));
            }
            Body::Sense => {
                for side in [-1.0, 1.0] {
                    let line: Vec<_> = [[33.7, 9.0], [33.2, 17.0], [32.2, 27.0], [31.0, 34.0]].iter().map(|[x, y]| to([x * side, *y])).collect();
                    soft_light(p, to([33.0 * side, 21.0]), 20.0 * k, tone.gamma_multiply(0.55));
                    p.add(egui::Shape::line(line, Stroke::new((1.5 * k).max(1.0), mix(tone, c::WHITE, 0.2))));
                }
            }
            _ => soft_light(p, to(at.home), 20.0 * k, c::WHITE.gamma_multiply(0.16)),
        }
        // The four's signs, or the buttons lit.
        let inks = four(shown.model.make());
        for (n, (bit, [dx, dy])) in [(pad::A, [0.0, 1.0]), (pad::B, [1.0, 0.0]), (pad::X, [-1.0, 0.0]), (pad::Y, [0.0, -1.0])].into_iter().enumerate() {
            let mid = to([at.four[0] + dx * at.apart, at.four[1] + dy * at.apart]);
            let mut ink = inks[n];
            if holds(bit) {
                soft_light(p, mid, 18.0 * k, ink);
                p.circle_filled(mid, at.button * k, ink);
                ink = c::FRAME;
            } else if body == Body::Sense {
                ink = grey(120);
            }
            sign(p, mid, shown.model.make(), n, at.button * k * 0.92, ink);
        }
        for (bit, [dx, dy]) in [(pad::UP, [0.0, -1.0]), (pad::RIGHT, [1.0, 0.0]), (pad::DOWN, [0.0, 1.0]), (pad::LEFT, [-1.0, 0.0])] {
            if holds(bit) {
                let mid = to([at.cross[0] + dx * 9.6, at.cross[1] + dy * 9.6]);
                soft_light(p, mid, 16.0 * k, tone);
                p.circle_filled(mid, 3.4 * k, mix(tone, c::WHITE, 0.4));
            }
        }
        for (bit, at) in [(pad::VIEW, at.small[0]), (pad::START, at.small[1]), (pad::HOME, at.home)] {
            if holds(bit) {
                soft_light(p, to(at), 16.0 * k, tone);
                p.circle_filled(to(at), 3.0 * k, mix(tone, c::WHITE, 0.5));
            }
        }
        // The sticks, where they are.
        let light = matches!(body, Body::Xbox360);
        for (n, mid) in at.sticks.into_iter().enumerate() {
            let push = vec2(f32::from(shown.sticks[n * 2]), -f32::from(shown.sticks[n * 2 + 1])) / 8.0;
            let o = to(mid) + push.clamp(vec2(-1.0, -1.0), vec2(1.0, 1.0)) * 3.6 * k;
            let r = at.stick * k;
            p.circle_filled(o + vec2(0.0, 1.6 * k), r, Color32::from_black_alpha(110));
            p.circle_filled(o, r, if light { grey(96) } else { grey(54) });
            p.circle_filled(o, r * 0.94, if light { grey(70) } else { grey(36) });
            p.circle_filled(o, r * 0.72, if light { grey(88) } else { grey(48) });
            p.circle_filled(o + vec2(0.0, 0.7 * k), r * 0.66, if light { grey(62) } else { grey(30) });
            if push.length() > 0.3 {
                p.circle_stroke(o, r * 0.94, Stroke::new((1.4 * k).max(1.0), tone));
            }
        }
    }
}

/// A light around `mid`, added to what is under it.
fn soft_light(p: &egui::Painter, mid: egui::Pos2, radius: f32, color: Color32) {
    let [r, g, b, _] = color.to_array();
    super::pad_mode::glow(p, mid, radius, Color32::from_rgba_premultiplied(r, g, b, 0).gamma_multiply(0.55));
}

/// The sign of one of the four (below, right, left, above), `r` its button's size.
fn sign(p: &egui::Painter, o: egui::Pos2, make: Make, n: usize, r: f32, ink: Color32) {
    if make == Make::Xbox {
        let g = p.layout_no_wrap(["A", "B", "X", "Y"][n].to_owned(), head_font(r * 1.3), ink);
        p.galley(o - g.size() / 2.0, g, ink);
        return;
    }
    let (r, line) = (r * 0.46, Stroke::new((r * 0.17).max(0.9), ink));
    match n {
        0 => {
            p.line_segment([o - vec2(r, r), o + vec2(r, r)], line);
            p.line_segment([o + vec2(r, -r), o + vec2(-r, r)], line);
        }
        1 => drop(p.circle_stroke(o, r * 1.14, line)),
        2 => drop(p.rect_stroke(Rect::from_center_size(o, vec2(r, r) * 1.95), CornerRadius::ZERO, line, StrokeKind::Middle)),
        _ => {
            let shape = [vec2(0.0, -1.25), vec2(1.18, 0.82), vec2(-1.18, 0.82)].map(|v| o + v * r);
            p.add(egui::Shape::closed_line(shape.to_vec(), line));
        }
    }
}

/// A pad's button drawn at `left`, `k` times its size; its width.
pub(super) fn pad_cap(ui: &egui::Ui, left: egui::Pos2, make: Make, key: Key, k: f32) -> f32 {
    let r = 11.0 * k;
    let p = ui.painter();
    let sony = make == Make::PlayStation;
    let word = match key {
        Key::Prev => Some(if sony { "L1" } else { "LB" }),
        Key::Next => Some(if sony { "R1" } else { "RB" }),
        Key::Start if sony => Some("OPTIONS"),
        _ => None,
    };
    if let Some(word) = word {
        let f = font(11.0 * k, "semibold");
        let w = text_w(ui, word, f.clone()) + 15.0 * k;
        let plate = Rect::from_min_size(pos2(left.x, left.y - 10.0 * k), vec2(w, 20.0 * k));
        p.rect_filled(plate, CornerRadius::same((6.0 * k) as u8), c::RAISE_HI);
        p.rect_stroke(plate, CornerRadius::same((6.0 * k) as u8), Stroke::new(1.0, c::SUBTLE), StrokeKind::Inside);
        paint_text(ui, plate.center(), Align2::CENTER_CENTER, word, f, c::TEXT);
        return w;
    }
    if matches!(key, Key::Up | Key::Down | Key::Left | Key::Right) {
        // The cross between its two ways.
        let o = left + vec2(18.0 * k, 0.0);
        for half in [vec2(9.0, 3.2), vec2(3.2, 9.0)] {
            p.rect_filled(Rect::from_center_size(o, half * 2.0 * k), CornerRadius::same(2), c::SUBTLE);
        }
        for way in [-1.0, 1.0] {
            let tip = o + vec2(18.0 * way * k, 0.0);
            let back = vec2(-5.4 * way, 4.6 * way) * k;
            p.add(egui::Shape::convex_polygon(vec![tip, tip + back, tip + vec2(back.x, -back.y)], c::TEXT, Stroke::NONE));
        }
        return 36.0 * k;
    }
    let o = left + vec2(r, 0.0);
    let four_of = |n: usize| {
        let ink = four(make)[n];
        if sony {
            p.circle_filled(o, r, Color32::from_rgb(28, 28, 34));
            p.circle_stroke(o, r - 0.6, Stroke::new(1.2, ink.gamma_multiply(0.75)));
            sign(p, o, make, n, r, ink);
        } else {
            p.circle_filled(o, r, ink);
            sign(p, o, make, n, r, Color32::from_rgb(16, 16, 20));
        }
    };
    match key {
        Key::Accept => four_of(0),
        Key::Back => four_of(1),
        Key::Full => four_of(3),
        Key::Home if sony => {
            p.circle_filled(o, r, c::WHITE);
            paint_text(ui, o, Align2::CENTER_CENTER, "PS", font(10.5 * k, "semibold"), Color32::from_rgb(16, 32, 96));
        }
        Key::Home => {
            p.circle_filled(o, r, c::WHITE);
            for side in [-1.0, 1.0] {
                p.line_segment([o + vec2(-r * 0.56 * side, -r * 0.62), o + vec2(r * 0.56 * side, r * 0.62)], Stroke::new(2.6 * k, Color32::from_rgb(24, 24, 30)));
            }
        }
        _ => {
            p.circle_filled(o, r, c::RAISE_HI);
            p.circle_stroke(o, r - 0.5, Stroke::new(1.0, c::SUBTLE));
            for y in [-3.4, 0.0, 3.4] {
                p.hline(o.x - 4.4 * k..=o.x + 4.4 * k, o.y + y * k, Stroke::new(1.4 * k, c::TEXT));
            }
        }
    }
    r * 2.0
}

/// The colour of a battery's phase: blue charging or full, green, yellow, red.
pub(super) fn phase_ink(b: Battery) -> Color32 {
    match b.phase() {
        Phase::Charging | Phase::Full => Color32::from_rgb(64, 156, 255),
        Phase::Good => Color32::from_rgb(52, 211, 120),
        Phase::Half => Color32::from_rgb(251, 200, 40),
        Phase::Low => Color32::from_rgb(255, 66, 72),
    }
}

/// And its word.
pub(super) fn phase_word(b: Battery) -> &'static str {
    match b.phase() {
        Phase::Charging => "bat_charging",
        Phase::Full => "bat_full",
        Phase::Good => "bat_good",
        Phase::Half => "bat_half",
        Phase::Low => "bat_low",
    }
}

/// How a battery's charge is said: a number, where the pad tells one.
fn percent(b: Battery) -> Option<String> {
    if let Charge::Percent(p) = b.charge { Some(format!("{p}%")) } else { None }
}

/// The width of [`battery_mark`], `k` times its size.
pub(super) fn battery_w(ui: &egui::Ui, b: Battery, k: f32) -> f32 {
    27.0 * k + percent(b).map_or(0.0, |p| 7.0 * k + text_w(ui, &p, font(13.0 * k, "semibold")))
}

/// A battery from `left` on: how full, in its phase's colour, a bolt over it while it charges, and its number.
pub(super) fn battery_mark(ui: &egui::Ui, left: egui::Pos2, b: Battery, k: f32) {
    let ink = phase_ink(b);
    let p = ui.painter();
    let cell = Rect::from_min_size(pos2(left.x, left.y - 6.5 * k), vec2(24.0, 13.0) * k);
    p.rect_filled(cell, CornerRadius::same((3.6 * k) as u8), Color32::from_black_alpha(90));
    p.rect_stroke(cell, CornerRadius::same((3.6 * k) as u8), Stroke::new(1.3 * k, c::WHITE.gamma_multiply(0.85)), StrokeKind::Inside);
    p.rect_filled(Rect::from_min_size(pos2(cell.right() + 0.8 * k, left.y - 2.3 * k), vec2(2.0, 4.6) * k), CornerRadius::same(1), c::WHITE.gamma_multiply(0.85));
    let inside = cell.shrink(2.7 * k);
    p.rect_filled(Rect::from_min_size(inside.min, vec2((inside.width() * b.full()).max(2.0 * k), inside.height())), CornerRadius::same((1.6 * k) as u8), ink);
    if b.phase() == Phase::Charging {
        let o = cell.center();
        let bolt = [[1.6, -5.4], [-3.4, 1.0], [-0.4, 1.0], [-1.6, 5.4], [3.4, -1.0], [0.4, -1.0]].map(|[x, y]: P| o + vec2(x, y) * k);
        // (Two halves: each convex.)
        for part in [[bolt[0], bolt[5], bolt[2], bolt[1]], [bolt[3], bolt[2], bolt[5], bolt[4]]] {
            p.add(egui::Shape::convex_polygon(part.to_vec(), c::WHITE, Stroke::new(0.8 * k, c::WHITE)));
        }
    }
    if let Some(number) = percent(b) {
        paint_text(ui, pos2(cell.right() + 9.5 * k, left.y), Align2::LEFT_CENTER, &number, font(13.0 * k, "semibold"), mix(ink, c::WHITE, 0.25));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each drawing is there, both its halves the same but for what is on them, and nothing past it.
    #[test]
    fn the_pads_are_drawn_whole() {
        for body in [Body::Ds4, Body::Sense, Body::Xbox, Body::Xbox360] {
            let image = picture(body, 704);
            let (w, h) = (image.width(), image.height());
            let at = |x: usize, y: usize| image.pixels()[y * w + x];
            for (x, y) in [(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1), (w / 2, h - 1)] {
                assert_eq!(at(x, y).a(), 0, "{body:?} {x} {y}");
            }
            assert_eq!(at(w / 2, h / 2).a(), 255, "{body:?}");
            for y in (0..h).step_by(7) {
                for x in (0..w / 2).step_by(7) {
                    assert!(at(x, y).a().abs_diff(at(w - 1 - x, y).a()) < 12, "{body:?} {x} {y}");
                }
            }
            // It leaves its measure nowhere.
            assert!((0..h).all(|y| at(0, y).a() == 0 && at(w - 1, y).a() == 0) && (0..w).all(|x| at(x, 0).a() == 0), "{body:?} is cut");
            if let Some(dir) = std::env::var_os("AURIX_PANEL_SHOT") {
                let mut file = format!("P6\n{w} {h}\n255\n").into_bytes();
                for p in image.pixels() {
                    let k = 1.0 - f32::from(p.a()) / 255.0;
                    file.extend([(p.r(), 22.0), (p.g(), 22.0), (p.b(), 28.0)].map(|(v, back)| (f32::from(v) + back * k) as u8));
                }
                std::fs::write(std::path::Path::new(&dir).join(format!("pad-{body:?}.ppm")), file).unwrap();
            }
        }
    }
}
