//! Typefaces.

use egui::{
    Context, FontData, FontDefinitions, FontFamily, FontTweak,
    epaint::text::{FontInsert, FontPriority, InsertFontFamily, VariationCoords},
};
use std::borrow::Cow;

/// The typefaces of a theme, as egui font families.
///
/// Any TrueType or OpenType font can be used, from a file or built into the program:
///
/// ```
/// # fn start(ctx: &egui::Context, bytes: Vec<u8>) {
/// use viewr::{Fonts, Theme};
///
/// // Such as from include_bytes!("Lato.ttf") or std::fs::read("Lato.ttf").
/// let fonts = Fonts::load(ctx, "Lato", bytes).unwrap_or_default();
/// viewr::install(ctx, Theme::default().fonts(fonts));
/// # }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Fonts {
    /// The name to show in a list of fonts.
    pub name: Cow<'static, str>,
    /// Ordinary text.
    pub text: FontFamily,
    /// Text where every character has the same width.
    pub mono: FontFamily,
}

impl Default for Fonts {
    /// IBM Plex, or egui's fonts without the `fonts` feature.
    fn default() -> Self {
        #[cfg(feature = "fonts")]
        return Self::plex();
        #[cfg(not(feature = "fonts"))]
        Self::EGUI
    }
}

impl Fonts {
    /// The fonts egui is set up with.
    pub const EGUI: Self = Self { name: Cow::Borrowed("egui"), text: FontFamily::Proportional, mono: FontFamily::Monospace };

    /// Families that egui has been given already. Text in one it was not given falls back to other fonts, or shows as boxes.
    pub fn new(name: impl Into<Cow<'static, str>>, text: FontFamily, mono: FontFamily) -> Self {
        Self { name: name.into(), text, mono }
    }

    /// Gives egui a font of your own, for ordinary text. Text of one width stays in the default font until it is given one with
    /// [`load_mono`](Self::load_mono). Symbols that the font lacks come from egui's.
    ///
    /// Returns `None` when the bytes are not a TrueType or OpenType font. One that is damaged inside can still stop the program
    /// when it is drawn, so do not load fonts from a source you do not trust. Pass the result to [`install`](crate::install), which
    /// uses it from the next frame on. The name stands for the font: once it is loaded, loading it again keeps the first.
    pub fn load(ctx: &Context, name: impl Into<Cow<'static, str>>, font: impl Into<Cow<'static, [u8]>>) -> Option<Self> {
        let name = name.into();
        let text = give(ctx, &format!("viewr.text.{name}"), font.into())?;
        Some(Self { name, text, ..Self::default() })
    }
    /// The same for text where every character has the same width.
    pub fn load_mono(mut self, ctx: &Context, font: impl Into<Cow<'static, [u8]>>) -> Option<Self> {
        self.mono = give(ctx, &format!("viewr.mono.{}", self.name), font.into())?;
        Some(self)
    }

    /// IBM Plex Sans and Mono.
    #[cfg(feature = "fonts")]
    pub fn plex() -> Self {
        Self::new("IBM Plex", FontFamily::Name(PLEX.into()), FontFamily::Name(PLEX_MONO.into()))
    }
    /// Atkinson Hyperlegible, whose letters are drawn to be told apart by readers with low vision, and its Mono.
    #[cfg(feature = "fonts")]
    pub fn atkinson() -> Self {
        Self::new("Atkinson Hyperlegible", FontFamily::Name(ATKINSON.into()), FontFamily::Name(ATKINSON_MONO.into()))
    }
}

#[cfg(feature = "fonts")]
const PLEX: &str = "viewr-plex";
#[cfg(feature = "fonts")]
const PLEX_MONO: &str = "viewr-plex-mono";
#[cfg(feature = "fonts")]
const ATKINSON: &str = "viewr-atkinson";
#[cfg(feature = "fonts")]
const ATKINSON_MONO: &str = "viewr-atkinson-mono";

/// The weight of ordinary text, in a font that has several. Some start from their thinnest.
const REGULAR: f32 = 400.0;

/// Gives egui the bundled fonts, beside those it has.
#[cfg(feature = "fonts")]
pub(super) fn add(ctx: &Context) {
    for (name, font) in [
        (PLEX, &include_bytes!("../../assets/fonts/PlexSans.ttf")[..]),
        (PLEX_MONO, include_bytes!("../../assets/fonts/PlexMono.ttf")),
        (ATKINSON, include_bytes!("../../assets/fonts/AtkinsonHyperlegible.ttf")),
        (ATKINSON_MONO, include_bytes!("../../assets/fonts/AtkinsonHyperlegibleMono.ttf")),
    ] {
        give(ctx, name, Cow::Borrowed(font));
    }
}

#[cfg(not(feature = "fonts"))]
pub(super) fn add(_: &Context) {}

/// Gives egui a font as a family with this name, when it is one that egui can read: it stops the program on any other.
fn give(ctx: &Context, name: &str, font: Cow<'static, [u8]>) -> Option<FontFamily> {
    readable(&font)?;
    let family = FontFamily::Name(name.into());
    let place = |priority| vec![InsertFontFamily { family: family.clone(), priority }];
    let mut data = match font {
        Cow::Borrowed(font) => FontData::from_static(font),
        Cow::Owned(font) => FontData::from_owned(font),
    };
    data.tweak = FontTweak { coords: VariationCoords::new([(b"wght", REGULAR)]), ..FontTweak::default() };
    ctx.add_font(FontInsert::new(name, data, place(FontPriority::Highest)));
    // egui's fonts come after it, for the symbols it lacks.
    let egui = FontDefinitions::default();
    for other in &egui.families[&FontFamily::Proportional] {
        let data = (*egui.font_data[other]).clone();
        ctx.add_font(FontInsert::new(&format!("{name}-{other}"), data, place(FontPriority::Lowest)));
    }
    Some(family)
}

/// Whether these are the bytes of a whole TrueType or OpenType font, or a collection of them, going by its list of tables.
fn readable(font: &[u8]) -> Option<()> {
    let bytes = |at: usize, count: usize| font.get(at..at.checked_add(count)?);
    let long = |at| Some(u32::from_be_bytes(bytes(at, 4)?.try_into().ok()?) as usize);
    // A collection starts with where its fonts are, of which the first is used.
    let start = if bytes(0, 4)? == b"ttcf" { long(12)? } else { 0 };
    if ![&[0, 1, 0, 0], b"OTTO", b"true"].contains(&<&[u8; 4]>::try_from(bytes(start, 4)?).ok()?) {
        return None;
    }
    let count = usize::from(u16::from_be_bytes(bytes(start.checked_add(4)?, 2)?.try_into().ok()?));
    let mut needed = vec![b"cmap", b"head", b"hhea", b"hmtx", b"maxp"];
    for table in 0..count {
        let entry = start.checked_add(12 + 16 * table)?;
        let name = bytes(entry, 4)?;
        bytes(long(entry + 8)?, long(entry + 12)?)?;
        needed.retain(|n| &n[..] != name);
    }
    needed.is_empty().then_some(())
}
