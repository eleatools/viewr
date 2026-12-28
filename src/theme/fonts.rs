//! Typefaces.

use egui::{Context, FontFamily};

/// The typefaces of a theme, as egui font families.
///
/// To use fonts of your own, add them to egui with [`Context::add_font`] and name their families here. egui stops the program
/// when a family it was not given is drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Fonts {
    /// The name to show in a list of fonts.
    pub name: &'static str,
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
    pub const EGUI: Self = Self { name: "egui", text: FontFamily::Proportional, mono: FontFamily::Monospace };

    /// Families of your own.
    pub fn new(name: &'static str, text: FontFamily, mono: FontFamily) -> Self {
        Self { name, text, mono }
    }
    /// IBM Plex Sans and Mono.
    #[cfg(feature = "fonts")]
    pub fn plex() -> Self {
        Self::new("IBM Plex", FontFamily::Name(PLEX.into()), FontFamily::Name(PLEX_MONO.into()))
    }
    /// Inter and JetBrains Mono.
    #[cfg(feature = "fonts")]
    pub fn inter() -> Self {
        Self::new("Inter", FontFamily::Name(INTER.into()), FontFamily::Name(JETBRAINS.into()))
    }
}

#[cfg(feature = "fonts")]
const PLEX: &str = "viewr-plex";
#[cfg(feature = "fonts")]
const PLEX_MONO: &str = "viewr-plex-mono";
#[cfg(feature = "fonts")]
const INTER: &str = "viewr-inter";
#[cfg(feature = "fonts")]
const JETBRAINS: &str = "viewr-jetbrains";

/// Gives egui the bundled fonts, beside those it has.
#[cfg(feature = "fonts")]
pub(super) fn add(ctx: &Context) {
    use egui::{
        FontData, FontDefinitions,
        epaint::text::{FontInsert, FontPriority, InsertFontFamily},
    };
    let families = [PLEX, PLEX_MONO, INTER, JETBRAINS];
    for (name, data) in families.into_iter().zip([
        &include_bytes!("../../assets/fonts/PlexSans.ttf")[..],
        include_bytes!("../../assets/fonts/PlexMono.ttf"),
        include_bytes!("../../assets/fonts/Inter.ttf"),
        include_bytes!("../../assets/fonts/JetBrainsMono.ttf"),
    ]) {
        let family = InsertFontFamily { family: FontFamily::Name(name.into()), priority: FontPriority::Highest };
        ctx.add_font(FontInsert::new(name, FontData::from_static(data), vec![family]));
    }
    // egui's fonts come after ours in each family, for the symbols ours lack.
    let egui = FontDefinitions::default();
    for name in &egui.families[&FontFamily::Proportional] {
        let to = families.map(|f| InsertFontFamily { family: FontFamily::Name(f.into()), priority: FontPriority::Lowest });
        ctx.add_font(FontInsert::new(&format!("viewr-{name}"), (*egui.font_data[name]).clone(), to.to_vec()));
    }
}

#[cfg(not(feature = "fonts"))]
pub(super) fn add(_: &Context) {}
