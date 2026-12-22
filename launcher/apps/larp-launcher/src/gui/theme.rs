//! Launcher colour themes. Everything here is cosmetic: views keep painting with the default
//! tokens from `paint.rs`, and [`Painter`] swaps those tokens for the active theme's colours.
use super::paint;
use larp_ui::{
    primitives::{FramePacket, Rect, Shape},
    raster::Image,
    text::TextSystem,
    theme::{Rgba, TypeToken},
    views,
};
use std::ops::{Deref, DerefMut};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Theme {
    #[default]
    Dusk,
    ViceCity,
}

/// Default token -> Vice City token. Status colours (amber, green) and trophy tiers are not
/// listed, so they look the same in both themes.
pub(super) const VICE_CITY: [(Rgba, Rgba); 12] = [
    (paint::BASE, Rgba::hex(0x17062e)),
    (paint::PANEL, Rgba::hex(0x2c1152)),
    (paint::LINE, Rgba::hex(0x7a3aa0)),
    (paint::SUB, Rgba::hex(0xdcc8f2)),
    (paint::CYAN, Rgba::hex(0x3df7ff)),
    (paint::PINK, Rgba::hex(0xff88d0)),
    (paint::ALERT, Rgba::hex(0x5a1440)),
    (paint::RAISED, Rgba::hex(0x3a1868)),
    (paint::HOVER, Rgba::hex(0x4a2080)),
    (paint::SELECTED, Rgba::hex(0x0b3b54)),
    (paint::TOAST, Rgba::hex(0x0d3f5c)),
    (paint::NOTICE, Rgba::hex(0x123a5c)),
];
pub(super) const VICE_CITY_GRAD: [Rgba; 3] = [
    Rgba::hex(0xffa04a),
    Rgba::hex(0xff5fa8),
    Rgba::hex(0xc970ff),
];

impl Theme {
    pub(crate) fn color(self, c: Rgba) -> Rgba {
        if self == Self::Dusk {
            return c;
        }
        VICE_CITY
            .iter()
            .find(|(from, _)| (from.r, from.g, from.b) == (c.r, c.g, c.b))
            .map_or(c, |(_, to)| to.with_alpha(c.a))
    }

    pub(super) fn gradient(self, stops: [Rgba; 3]) -> [Rgba; 3] {
        if self == Self::ViceCity && stops == paint::GRAD {
            VICE_CITY_GRAD
        } else {
            stops.map(|c| self.color(c))
        }
    }

    /// Opacity of the sheet that covers the backdrop during setup.
    pub(super) fn setup_alpha(self) -> u8 {
        match self {
            Self::Dusk => 155,
            Self::ViceCity => 170,
        }
    }

    /// Opacity of the sheet that covers the backdrop on every page except Home and setup.
    pub(super) fn sheet_alpha(self) -> u8 {
        match self {
            Self::Dusk => 251,
            Self::ViceCity => 238,
        }
    }

    /// Where the backdrop starts fading into the base colour, and over what height.
    pub(super) fn fade(self) -> (f32, f32) {
        match self {
            Self::Dusk => (310., 237.),
            Self::ViceCity => (420., 300.),
        }
    }
}

/// The shared painter with theme colours applied on the way in.
pub(crate) struct Painter<'a> {
    inner: views::Painter<'a>,
    pub(super) theme: Theme,
}

impl<'a> Deref for Painter<'a> {
    type Target = views::Painter<'a>;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl DerefMut for Painter<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

impl<'a> Painter<'a> {
    pub(super) fn new(packet: &'a mut FramePacket, text: &'a mut TextSystem, theme: Theme) -> Self {
        Self {
            inner: views::Painter::new(packet, text),
            theme,
        }
    }
    pub(super) fn rect(&mut self, r: Rect, color: Rgba, radius: f32) {
        self.inner.rect(r, self.theme.color(color), radius)
    }
    pub(super) fn rect_corners(&mut self, r: Rect, color: Rgba, radii: [f32; 4]) {
        self.inner.rect_corners(r, self.theme.color(color), radii)
    }
    pub(super) fn shape(&mut self, r: Rect, shape: Shape, color: Rgba) {
        self.inner.shape(r, shape, self.theme.color(color))
    }
    pub(super) fn gradient(&mut self, r: Rect, stops: [Rgba; 3], angle_deg: f32, radius: f32) {
        self.inner
            .gradient(r, self.theme.gradient(stops), angle_deg, radius)
    }
    pub(super) fn border(
        &mut self,
        r: Rect,
        color: Rgba,
        stroke: f32,
        radius: f32,
        glow: Option<(Rgba, f32)>,
    ) {
        let theme = self.theme;
        let glow = glow.map(|(c, px)| (theme.color(c), px));
        self.inner
            .border(r, theme.color(color), stroke, radius, glow)
    }
    pub(super) fn text(
        &mut self,
        s: &str,
        x: f32,
        baseline: f32,
        token: TypeToken,
        color: Rgba,
        tabular: bool,
    ) -> f32 {
        let color = self.theme.color(color);
        self.inner.text(s, x, baseline, token, color, tabular)
    }
    pub(super) fn text_right(
        &mut self,
        s: &str,
        right: f32,
        baseline: f32,
        token: TypeToken,
        color: Rgba,
        tabular: bool,
    ) -> f32 {
        let color = self.theme.color(color);
        self.inner
            .text_right(s, right, baseline, token, color, tabular)
    }
    pub(super) fn text_center(
        &mut self,
        s: &str,
        cx: f32,
        baseline: f32,
        token: TypeToken,
        color: Rgba,
    ) {
        let color = self.theme.color(color);
        self.inner.text_center(s, cx, baseline, token, color)
    }
    pub(super) fn wrap(
        &mut self,
        s: &str,
        x: f32,
        baseline: f32,
        max_w: f32,
        token: TypeToken,
        color: Rgba,
    ) -> f32 {
        let color = self.theme.color(color);
        self.inner.wrap(s, x, baseline, max_w, token, color)
    }
}

type Rgb = [f32; 3];
const HORIZON: f32 = 470.;
const SUN: [f32; 2] = [925., 238.];
const SUN_R: f32 = 128.;

fn rgb(v: u32) -> Rgb {
    [(v >> 16) as u8, (v >> 8) as u8, v as u8].map(f32::from)
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t.clamp(0., 1.))
}

fn ramp(stops: &[(f32, u32)], v: f32) -> Rgb {
    for pair in stops.windows(2) {
        if v <= pair[1].0 {
            return mix(
                rgb(pair[0].1),
                rgb(pair[1].1),
                (v - pair[0].0) / (pair[1].0 - pair[0].0),
            );
        }
    }
    rgb(stops[stops.len() - 1].1)
}

fn noise(n: u32) -> f32 {
    let mut n = n.wrapping_mul(0x9e37_79b1);
    n = (n ^ (n >> 15)).wrapping_mul(0x85eb_ca77);
    ((n ^ (n >> 13)) & 0xffff) as f32 / 65535.
}

/// Pixel canvas addressed in the launcher's 1280x800 layout units.
struct Canvas {
    img: Image,
    s: f32,
    x: f32,
    y: f32,
}

impl Canvas {
    fn blend(&mut self, u: u32, v: u32, c: Rgb, a: f32) {
        let i = ((v * self.img.width + u) * 4) as usize;
        for (p, c) in self.img.rgba[i..i + 3].iter_mut().zip(c) {
            *p = (*p as f32 + (c - *p as f32) * a).round() as u8;
        }
    }

    /// Pixel range covering a span of layout units, clamped to the image.
    fn span(&self, from: f32, to: f32, vertical: bool) -> std::ops::Range<u32> {
        let (origin, size) = if vertical {
            (self.y, self.img.height)
        } else {
            (self.x, self.img.width)
        };
        let px = |v: f32| ((origin + v) * self.s).clamp(0., size as f32);
        px(from).floor() as u32..px(to).ceil() as u32
    }

    /// Anti-aliased line with round ends whose width goes from `wa` to `wb`.
    fn stroke(&mut self, a: [f32; 2], b: [f32; 2], wa: f32, wb: f32, c: Rgb) {
        let pad = wa.max(wb) + 1. / self.s;
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = (dx * dx + dy * dy).max(1e-6);
        for v in self.span(a[1].min(b[1]) - pad, a[1].max(b[1]) + pad, true) {
            for u in self.span(a[0].min(b[0]) - pad, a[0].max(b[0]) + pad, false) {
                let px = (u as f32 + 0.5) / self.s - self.x - a[0];
                let py = (v as f32 + 0.5) / self.s - self.y - a[1];
                let t = ((px * dx + py * dy) / len).clamp(0., 1.);
                let d = (px - dx * t).hypot(py - dy * t);
                let half = (wa + (wb - wa) * t) * 0.5;
                let cover = ((half - d) * self.s + 0.5).clamp(0., 1.);
                if cover > 0. {
                    self.blend(u, v, c, cover);
                }
            }
        }
    }

    fn palm(&mut self, foot: [f32; 2], crown: [f32; 2], size: f32, c: Rgb) {
        let bend = [
            foot[0] + (crown[0] - foot[0]) * 0.15,
            (foot[1] + crown[1]) * 0.5,
        ];
        let curve = |a: [f32; 2], m: [f32; 2], b: [f32; 2], t: f32| -> [f32; 2] {
            std::array::from_fn(|i| {
                a[i] * (1. - t) * (1. - t) + 2. * m[i] * t * (1. - t) + b[i] * t * t
            })
        };
        for i in 0..16 {
            let (t0, t1) = (i as f32 / 16., (i + 1) as f32 / 16.);
            let width = |t: f32| size * (0.11 - 0.05 * t);
            self.stroke(
                curve(foot, bend, crown, t0),
                curve(foot, bend, crown, t1),
                width(t0),
                width(t1),
                c,
            );
        }
        // Fronds arc out from the crown, and leaflets hang from both sides of each frond.
        for (dx, dy, lift) in [
            (-1.00, 0.34, 0.42),
            (-0.92, -0.10, 0.44),
            (-0.60, -0.46, 0.34),
            (-0.10, -0.62, 0.16),
            (0.44, -0.54, 0.28),
            (0.86, -0.20, 0.44),
            (1.00, 0.26, 0.46),
            (0.62, 0.62, 0.36),
            (-0.60, 0.66, 0.36),
        ] {
            let tip = [crown[0] + dx * size, crown[1] + dy * size];
            let mid = [
                crown[0] + dx * size * 0.5,
                crown[1] + (dy * 0.5 - lift) * size,
            ];
            for i in 0..18 {
                let (t0, t1) = (i as f32 / 18., (i + 1) as f32 / 18.);
                let (p, n) = (curve(crown, mid, tip, t0), curve(crown, mid, tip, t1));
                self.stroke(p, n, size * 0.035, size * 0.02, c);
                let leaf = size * 0.30 * (t1 * std::f32::consts::PI).sin().max(0.12);
                let (ux, uy) = (n[0] - p[0], n[1] - p[1]);
                let step = ux.hypot(uy).max(1e-3);
                let (ux, uy) = (ux / step, uy / step);
                for side in [-1., 1.] {
                    let end = [
                        n[0] + (ux * 0.7 - uy * side * 0.6) * leaf,
                        n[1] + (uy * 0.7 + ux * side * 0.6 + 0.45) * leaf,
                    ];
                    self.stroke(n, end, size * 0.035, size * 0.008, c);
                }
            }
        }
    }
}

/// Neon Miami sunset, drawn from code: banded sun, art-deco skyline, water grid and palms.
/// `s`, `x` and `y` are the scale and offset of the 1280x800 layout inside the window.
pub(super) fn vice_city_backdrop(w: u32, h: u32, s: f32, x: f32, y: f32) -> Image {
    const SKY: [(f32, u32); 6] = [
        (0., 0x1c0638),
        (0.28, 0x4c1080),
        (0.55, 0xa81c94),
        (0.76, 0xf23d86),
        (0.92, 0xff8a5c),
        (1., 0xffc46a),
    ];
    const SEA: [(f32, u32); 3] = [(0., 0x8a1f86), (0.25, 0x35106a), (1., 0x12042a)];
    let mut img = Image::new(w, h);
    for (v, line) in img.rgba.chunks_exact_mut(w as usize * 4).enumerate() {
        let ly = (v as f32 + 0.5) / s - y;
        let sky = ly < HORIZON;
        let row = if sky {
            ramp(&SKY, (ly + y) / (HORIZON + y))
        } else {
            ramp(&SEA, (ly - HORIZON) / (800. + y - HORIZON))
        };
        let depth = (ly - HORIZON).max(0.);
        // Horizontal grid lines bunch up towards the horizon.
        let ring = (depth / 5.).sqrt() * 1.6;
        let across = 1. - ((ring - ring.round()).abs() * 14.).min(1.);
        let dy = ly - SUN[1];
        let sun = mix(rgb(0xffe873), rgb(0xff3f9f), (dy + SUN_R) / (2. * SUN_R));
        // Bands cut through the lower part of the sun and widen downwards.
        let below = (dy + 18.) / SUN_R;
        let gap = below > 0. && ((dy + 18.) / 20.).fract() < 0.16 + below * 0.36;
        for (u, p) in line.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let lx = (u as f32 + 0.5) / s - x;
            let mut c = row;
            if sky {
                let d = (lx - SUN[0]).hypot(dy);
                let glow = (1. - d / 430.).max(0.);
                c = mix(c, rgb(0xff5cae), glow * glow * 0.55);
                if !gap {
                    c = mix(c, sun, (SUN_R - d) * s + 0.5);
                }
            } else {
                let lane = (lx - SUN[0]) / (depth + 14.) * 0.55;
                // Distance to the nearest lane line, measured square to that line.
                let slope = lane.round() / 0.55;
                let off = (lane - lane.round()).abs() / 0.55 * (depth + 14.);
                let along = 1. - (off / (1. + slope * slope).sqrt() * 0.7).min(1.);
                c = mix(c, rgb(0xff5fd2), across.max(along) * 0.6);
            }
            for (o, c) in p.iter_mut().zip(c) {
                *o = c.round() as u8;
            }
            p[3] = 255;
        }
    }
    let mut art = Canvas { img, s, x, y };
    // Stars, only in the dark upper sky and away from the sun.
    for i in 0..90 {
        let at = [
            noise(i * 3) * (1280. + 2. * x) - x,
            84. + noise(i * 3 + 1) * 130.,
        ];
        if (at[0] - SUN[0]).abs() > SUN_R + 30. {
            let size = 1. + noise(i * 3 + 2) * 1.2;
            art.stroke(at, at, size, size, rgb(0xf6d8ff));
        }
    }
    let blocks = ((1280. + 2. * x) / 44.).ceil() as u32;
    for i in 0..blocks {
        let left = i as f32 * 44. - x;
        let top = HORIZON - 34. - noise(i + 400) * 92.;
        let neon = if i % 2 == 0 { 0x3df7ff } else { 0xff5fd2 };
        // Stepped roofline: a wide body with a narrower crown.
        for (inset, from) in [(0., top + 16.), (11., top)] {
            for v in art.span(from, HORIZON, true) {
                for u in art.span(left + inset, left + 44. - inset, false) {
                    art.blend(u, v, rgb(0x240a4a), 1.);
                }
            }
        }
        art.stroke([left + 12., top], [left + 32., top], 2., 2., rgb(neon));
        // Home prints the preset and folder name here, so these towers stay unlit.
        if (0. ..340.).contains(&left) {
            continue;
        }
        for (n, wy) in (0..).map(|n| (n, top + 26. + n as f32 * 13.)) {
            if wy > HORIZON - 8. {
                break;
            }
            for col in 0..3 {
                if noise(i * 97 + n * 7 + col) > 0.6 {
                    let wx = left + 9. + col as f32 * 11.;
                    art.stroke([wx, wy], [wx + 4., wy], 3., 3., rgb(0xffc27a));
                }
            }
        }
    }
    let shadow = rgb(0x14042a);
    art.palm([1262., 560.], [1196., 168.], 92., shadow);
    art.palm([1290., 560.], [1262., 236.], 66., shadow);
    art.palm([628., 560.], [668., 176.], 78., shadow);
    art.img
}

#[cfg(test)]
mod tests {
    use super::*;
    use larp_ui::theme::contrast_ratio;

    #[test]
    fn default_theme_changes_no_colour() {
        assert_eq!(Theme::default(), Theme::Dusk);
        for (token, _) in VICE_CITY {
            assert_eq!(Theme::Dusk.color(token), token);
        }
        assert_eq!(Theme::Dusk.gradient(paint::GRAD), paint::GRAD);
    }

    #[test]
    fn vice_city_keeps_alpha_and_leaves_status_colours_alone() {
        let faded = Theme::ViceCity.color(paint::CYAN.alpha(0.4));
        assert_eq!(faded, Rgba::hex(0x3df7ff).alpha(0.4));
        for kept in [paint::WHITE, paint::AMBER, paint::GREEN, paint::DARK] {
            assert_eq!(Theme::ViceCity.color(kept), kept);
        }
    }

    #[test]
    fn vice_city_text_meets_wcag_aa_on_its_surfaces() {
        let vice = |c| Theme::ViceCity.color(c);
        for surface in [
            paint::BASE,
            paint::PANEL,
            paint::RAISED,
            paint::HOVER,
            paint::SELECTED,
            paint::TOAST,
            paint::NOTICE,
            paint::ALERT,
        ] {
            for text in [paint::WHITE, paint::SUB, paint::PINK, paint::AMBER] {
                let ratio = contrast_ratio(vice(text), vice(surface));
                assert!(ratio >= 4.5, "{text:?} on {surface:?}: {ratio:.2}");
            }
        }
        for fill in VICE_CITY_GRAD.into_iter().chain([vice(paint::CYAN)]) {
            assert!(contrast_ratio(paint::DARK, fill) >= 4.5, "{fill:?}");
        }
    }

    #[test]
    fn vice_city_backdrop_is_deterministic_opaque_and_fits_odd_window_shapes() {
        let a = vice_city_backdrop(320, 200, 0.25, 0., 0.);
        assert_eq!(a, vice_city_backdrop(320, 200, 0.25, 0., 0.));
        for (w, h) in [(320, 200), (500, 120), (160, 400), (1, 1)] {
            let s = (w as f32 / 1280.).min(h as f32 / 800.);
            let (x, y) = ((w as f32 / s - 1280.) / 2., (h as f32 / s - 800.) / 2.);
            let img = vice_city_backdrop(w, h, s, x, y);
            assert!(img.rgba.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
        }
    }
}
