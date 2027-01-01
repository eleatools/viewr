//! Colours.

use egui::Color32;
use std::borrow::Cow;

/// The colours of a theme. The built-in ones come in a dark and a light version; [`Palette::new`] makes one from three
/// colours.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Palette {
    /// The name to show in a list of palettes.
    pub name: Cow<'static, str>,
    /// Whether text is light on a dark ground.
    pub dark: bool,
    /// Background of the window.
    pub bg: Color32,
    /// Background of cards and panels.
    pub panel: Color32,
    /// Controls and other raised surfaces.
    pub raised: Color32,
    /// Borders and lines.
    pub line: Color32,
    /// Primary text.
    pub text: Color32,
    /// Secondary text.
    pub muted: Color32,
    /// Main actions, focus and what is chosen.
    pub accent: Color32,
    /// Text on top of `accent`.
    pub on_accent: Color32,
    /// Background of selected text.
    pub selection: Color32,
    /// Success.
    pub ok: Color32,
    /// Caution.
    pub warn: Color32,
    /// Failure, and actions that destroy something.
    pub error: Color32,
}

/// How far the colours worked out for a palette of one's own are from the background to the text, or to white in a light one.
const DARK_SURFACES: [f32; 2] = [0.035, 0.08];
const LIGHT_SURFACES: [f32; 2] = [0.6, 0.95];
const LINE: f32 = 0.18;
/// How far quieter text is from the text to the background.
const MUTED: f32 = 0.3;
/// How far a selection is from the panel to the accent.
const SELECTION: f32 = 0.3;

const fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// `a` moved towards `b` by `t`, from 0 to 1.
pub(crate) fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

/// The contrast between two opaque colours as [WCAG](https://www.w3.org/TR/WCAG22/#dfn-contrast-ratio) defines it, from 1 for
/// the same colour to 21 for black and white. Which of them is the text makes no difference.
///
/// Text needs 4.5 to be easy to read. Large text, and lines and marks that mean something, need 3.
///
/// ```
/// use viewr::{contrast, egui::Color32};
///
/// let cell = Color32::from_rgb(250, 204, 21);
/// assert!(contrast(Color32::BLACK, cell) > 4.5);
/// assert!(contrast(Color32::WHITE, cell) < 3.0);
/// ```
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let light = |c: Color32| {
        let f = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
    };
    let (x, y) = (light(a), light(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// Near-black or white, whichever is easier to read on `c`.
pub(crate) fn readable_on(c: Color32) -> Color32 {
    let dark = hex(0x0c0e10);
    if contrast(dark, c) >= contrast(Color32::WHITE, c) { dark } else { Color32::WHITE }
}

/// bg, panel, raised, line, text, muted, accent, on_accent, selection
const fn built_in(name: &'static str, dark: bool, c: [u32; 9]) -> Palette {
    Palette {
        name: Cow::Borrowed(name),
        dark,
        bg: hex(c[0]),
        panel: hex(c[1]),
        raised: hex(c[2]),
        line: hex(c[3]),
        text: hex(c[4]),
        muted: hex(c[5]),
        accent: hex(c[6]),
        on_accent: hex(c[7]),
        selection: hex(c[8]),
        ok: hex(if dark { 0x4cc38a } else { 0x1a7046 }),
        warn: hex(if dark { 0xf2c14e } else { 0x835a00 }),
        error: hex(if dark { 0xff7b7b } else { 0xa81c26 }),
    }
}

impl Palette {
    /// Neutral greys with a pale blue accent.
    pub const MONO_DARK: Self =
        built_in("Mono dark", true, [0x0b0c0d, 0x121416, 0x1b1e21, 0x2d3237, 0xe6e9ec, 0x9aa3ab, 0x9db8d0, 0x0b0c0d, 0x2a3a4a]);
    /// Neutral greys with a slate blue accent.
    pub const MONO_LIGHT: Self =
        built_in("Mono light", false, [0xe9eaec, 0xf6f6f7, 0xffffff, 0xc9ced4, 0x16181a, 0x535a61, 0x3d5f80, 0xffffff, 0xcbdaea]);
    /// Teal on blue-black.
    pub const TEAL_DARK: Self =
        built_in("Teal dark", true, [0x080e10, 0x0e1618, 0x152124, 0x23383d, 0xe0ecec, 0x8fa8aa, 0x35c4bd, 0x041211, 0x12413f]);
    /// Teal on pale grey-green.
    pub const TEAL_LIGHT: Self =
        built_in("Teal light", false, [0xe6eded, 0xf3f8f8, 0xffffff, 0xbfd1d1, 0x10201f, 0x466061, 0x0c6e6a, 0xffffff, 0xbfe3e0]);
    /// Olive green on near-black.
    pub const FIELD_DARK: Self =
        built_in("Field dark", true, [0x0c0e09, 0x13160f, 0x1c2016, 0x333a27, 0xe5e6d8, 0xa2a68e, 0xa9b665, 0x11140a, 0x38421f]);
    /// Olive green on cream.
    pub const FIELD_LIGHT: Self =
        built_in("Field light", false, [0xe8e8de, 0xf4f4ec, 0xfdfdf8, 0xc6c8b0, 0x1c1f14, 0x55593f, 0x4b5a23, 0xffffff, 0xd5dcb4]);
    /// Brick red on warm near-black.
    pub const BRICK_DARK: Self =
        built_in("Brick dark", true, [0x100c0a, 0x181311, 0x221b18, 0x3d302a, 0xede4de, 0xad9d93, 0xd9805a, 0x1a0d07, 0x4d2c1e]);
    /// Brick red on warm white.
    pub const BRICK_LIGHT: Self =
        built_in("Brick light", false, [0xede7e3, 0xf8f4f1, 0xfffdfb, 0xd4c3b8, 0x221915, 0x66544a, 0x9c4326, 0xffffff, 0xefd3c4]);
    /// The built-in palettes.
    pub const ALL: [Self; 8] = [
        Self::MONO_DARK,
        Self::MONO_LIGHT,
        Self::TEAL_DARK,
        Self::TEAL_LIGHT,
        Self::FIELD_DARK,
        Self::FIELD_LIGHT,
        Self::BRICK_DARK,
        Self::BRICK_LIGHT,
    ];

    /// A palette from its background, text and accent. The other colours are worked out from these and can be changed
    /// afterwards. Whether it is dark follows from the background and text.
    pub fn new(name: impl Into<Cow<'static, str>>, bg: Color32, text: Color32, accent: Color32) -> Self {
        let dark = contrast(text, Color32::BLACK) > contrast(bg, Color32::BLACK);
        let base = if dark { Self::MONO_DARK } else { Self::MONO_LIGHT };
        let (towards, surfaces) = if dark { (text, DARK_SURFACES) } else { (Color32::WHITE, LIGHT_SURFACES) };
        let [panel, raised] = surfaces.map(|part| mix(bg, towards, part));
        Self { name: name.into(), bg, panel, raised, line: mix(bg, text, LINE), text, muted: mix(text, bg, MUTED), ..base }
            .with_accent(accent)
    }

    /// Replaces the accent, the text on it and the selection.
    pub fn with_accent(mut self, accent: Color32) -> Self {
        self.accent = accent;
        self.on_accent = readable_on(accent);
        self.selection = mix(self.panel, accent, SELECTION);
        self
    }
}
