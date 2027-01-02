//! Colours for data, worked out from the theme.

use super::{Palette, Theme, contrast};
use egui::{
    Color32,
    ecolor::{gamma_u8_from_linear_f32, linear_f32_from_gamma_u8},
};

/// Colours for data that go with a theme: to tell categories or the lines of a chart apart, or to show amounts. They follow the palette,
/// dark or light, also one of your own.
///
/// ```
/// # fn draw(ui: &egui::Ui) {
/// use viewr::DataColors;
///
/// let colors = DataColors::new(&viewr::theme(ui));
/// let (first, second) = (colors.series(0), colors.series(1));
/// let half = colors.heat(0.5);
/// # }
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct DataColors {
    palette: Palette,
    /// The place in `HUES` of the first series.
    first: usize,
}

/// The hues of series, in degrees, with the lightness and strength of each in a dark and in a light palette. Neighbours differ most, also
/// to the colour-blind, and so do the last and the first, as the order can start anywhere.
const HUES: [(f32, [f32; 2], [f32; 2]); DataColors::SERIES] = [
    (255.0, [0.66, 0.15], [0.55, 0.17]),
    (45.0, [0.70, 0.17], [0.63, 0.18]),
    (172.0, [0.66, 0.12], [0.56, 0.11]),
    (78.0, [0.78, 0.15], [0.62, 0.13]),
    (0.0, [0.66, 0.19], [0.58, 0.20]),
    (143.0, [0.70, 0.18], [0.52, 0.16]),
    (290.0, [0.68, 0.15], [0.50, 0.20]),
    (22.0, [0.67, 0.17], [0.60, 0.21]),
];
/// The least contrast of a line or a mark with what is behind it, and how far its lightness moves at a time to get there.
const CONTRAST: f32 = 3.0;
const STEP: f32 = 0.01;
/// How far the least heat is from the panel to the accent, and the most from the accent to the text.
const COLD: f32 = 0.10;
const HOT: f32 = 0.35;
/// The least difference in lightness between the two, for an accent that hardly differs from the panel.
const SPREAD: f32 = 0.4;
/// How much of the strength of a colour is taken away at a time until a screen can show it.
const FADE: f32 = 0.96;

impl DataColors {
    /// How many series have a colour of their own, before the colours repeat.
    pub const SERIES: usize = 8;

    /// The colours that go with this theme. The first series has the hue nearest to its accent.
    pub fn new(theme: &Theme) -> Self {
        let [_, a, b] = oklab(theme.palette.accent);
        let accent = b.atan2(a).to_degrees();
        let away = |i: usize| ((HUES[i].0 - accent + 540.0).rem_euclid(360.0) - 180.0).abs();
        let first = (0..HUES.len()).min_by(|a, b| away(*a).total_cmp(&away(*b))).unwrap_or(0);
        Self { palette: theme.palette.clone(), first }
    }

    /// The colour of a series, by its index. They repeat beyond [`SERIES`](Self::SERIES), so name the series as well.
    pub fn series(&self, index: usize) -> Color32 {
        let p = &self.palette;
        let (hue, dark, light) = HUES[(self.first + index % HUES.len()) % HUES.len()];
        let ([mut l, c], step) = if p.dark { (dark, STEP) } else { (light, -STEP) };
        loop {
            let color = shown(l, c, hue);
            let stands_out = [p.bg, p.panel, p.raised].iter().all(|back| contrast(color, *back) >= CONTRAST);
            if stands_out || !(0.0..=1.0).contains(&l) {
                return color;
            }
            l += step;
        }
    }

    /// The colour of an amount, from 0 for the least to 1 for the most, which stands out most.
    pub fn heat(&self, amount: f32) -> Color32 {
        let p = &self.palette;
        let t = if amount.is_nan() { 0.0 } else { amount.clamp(0.0, 1.0) };
        let (panel, accent) = (oklab(p.panel), oklab(p.accent));
        let (cold, text) = (between(panel, accent, COLD), oklab(p.text));
        let (mut hot, mut part) = (between(accent, text, HOT), HOT);
        while (hot[0] - cold[0]).abs() < SPREAD && part < 1.0 {
            part += STEP;
            hot = between(accent, text, part);
        }
        srgb(between(cold, hot, t)).unwrap_or_else(|clipped| clipped)
    }
}

fn between(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// A colour by its lightness, strength and hue, as strong as a screen can show it.
fn shown(l: f32, mut c: f32, hue: f32) -> Color32 {
    let (sin, cos) = hue.to_radians().sin_cos();
    loop {
        match srgb([l, c * cos, c * sin]) {
            Ok(color) => return color,
            Err(clipped) if c < STEP => return clipped,
            Err(_) => c *= FADE,
        }
    }
}

/// A colour in Oklab, where distances are as large as they look: its lightness, green to red, and blue to yellow.
pub(crate) fn oklab(c: Color32) -> [f32; 3] {
    let [r, g, b] = [c.r(), c.g(), c.b()].map(linear_f32_from_gamma_u8);
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

/// The other way round. The error is the nearest colour that a screen can show.
fn srgb([l, a, b]: [f32; 3]) -> Result<Color32, Color32> {
    let cube = |v: f32| v * v * v;
    let x = cube(l + 0.396_337_78 * a + 0.215_803_76 * b);
    let y = cube(l - 0.105_561_346 * a - 0.063_854_17 * b);
    let z = cube(l - 0.089_484_18 * a - 1.291_485_5 * b);
    let rgb = [
        4.076_741_7 * x - 3.307_711_6 * y + 0.230_969_94 * z,
        -1.268_438 * x + 2.609_757_4 * y - 0.341_319_38 * z,
        -0.004_196_086_3 * x - 0.703_418_6 * y + 1.707_614_7 * z,
    ];
    let [r, g, b] = rgb.map(gamma_u8_from_linear_f32);
    let color = Color32::from_rgb(r, g, b);
    if rgb.iter().all(|v| (-0.001..=1.001).contains(v)) { Ok(color) } else { Err(color) }
}
