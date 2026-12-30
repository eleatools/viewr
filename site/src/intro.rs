//! The first page: what viewr is, and how to start with it.

use crate::{app::code_card, demos::Look};
use viewr::{
    Badge, Button, Card, Grid, Palette, Status, Style, TextInput,
    egui::{
        Context, FontData, FontFamily, FontId, Rect, RichText, Sense, Ui, Vec2,
        epaint::text::{FontInsert, FontPriority, FontTweak, InsertFontFamily, VariationCoords},
        vec2,
    },
    notify, theme,
};

const VIEWR: &str = include_str!("../../Cargo.toml");
const HELLO: &str = include_str!("../../examples/hello.rs");

/// The narrowest a card of this page gets.
const CARD: f32 = 340.0;
/// The size of the name and of the line under it, as a part of ordinary text.
const TITLE: f32 = 4.5;
const LEAD: f32 = 1.35;
/// The widest that line gets.
const LEAD_WIDTH: f32 = 620.0;

/// IBM Plex Sans as bold as it comes. viewr has the same file for ordinary text.
const PLEX: &[u8] = include_bytes!("../../assets/fonts/PlexSans.ttf");
const BOLD: &str = "title";

/// The font of the name of viewr.
pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(BOLD.into()))
}

/// The icon of viewr in the colours of the theme, as high as this: a switch, which looks like an eye too. The browser shows the same
/// from `web/icon.svg`, on whose square of 32 the lengths here are.
pub fn icon(ui: &mut Ui, size: f32) {
    let (palette, unit) = (&theme(ui).palette, size / 32.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 8.0 * unit, palette.accent);
    painter.rect_filled(Rect::from_center_size(rect.center(), vec2(24.0, 14.0) * unit), 7.0 * unit, palette.on_accent);
    painter.circle_filled(rect.center() + vec2(5.0, 0.0) * unit, 4.5 * unit, palette.accent);
}

pub fn add_title_font(ctx: &Context) {
    let mut data = FontData::from_static(PLEX);
    data.tweak = FontTweak { coords: VariationCoords::new([(b"wght", 700.0)]), ..FontTweak::default() };
    let family = InsertFontFamily { family: FontFamily::Name(BOLD.into()), priority: FontPriority::Highest };
    ctx.add_font(FontInsert::new(BOLD, data, vec![family]));
}

#[derive(Default)]
pub struct Intro {
    name: String,
}

/// The version of the library that is shown.
pub fn version() -> &'static str {
    in_manifest("version = \"")
}

/// The version without its last number, as it is written in Cargo.toml.
pub fn short(version: &str) -> &str {
    version.rsplit_once('.').map_or(version, |(short, _)| short)
}

fn in_manifest(start: &str) -> &'static str {
    VIEWR.lines().find_map(|line| line.strip_prefix(start)?.strip_suffix('"')).unwrap_or_default()
}

/// The commands that make an app with everything it needs, and the same as the lines of its Cargo.toml.
fn commands() -> [String; 2] {
    let (viewr, eframe) = (short(version()), in_manifest("eframe = \""));
    [
        "cargo new my-app\ncd my-app\ncargo add viewr eframe\n".into(),
        format!("[dependencies]\neframe = \"{eframe}\"\nviewr = \"{viewr}\"\n"),
    ]
}

/// The smallest example, without what it says of itself as an example.
fn hello() -> String {
    let lines = HELLO.lines().skip_while(|line| line.starts_with("//!") || line.is_empty());
    lines.map(|line| format!("{line}\n")).collect()
}

impl Intro {
    pub fn show(&mut self, ui: &mut Ui, look: &mut Look) {
        let t = theme(ui);
        ui.horizontal(|ui| {
            ui.label(RichText::new("viewr").font(bold(t.text_size * TITLE)).strong());
            Badge::new(version()).status(Status::Info).show(ui);
        });
        ui.scope(|ui| {
            ui.set_max_width(LEAD_WIDTH.min(ui.available_width()));
            let lead = "Ready-made components for egui, the Rust GUI library: forms, tables, menus, dialogs and window parts.";
            ui.label(RichText::new(lead).size(t.text_size * LEAD));
        });
        ui.weak("Everything on these pages is drawn with it. Each component has its options, and the code to copy.");
        ui.add_space(t.gap());

        Grid::new().min_width(CARD).show(ui, |grid| {
            grid.cell(|ui| Card::new("Choose a look").show(ui, |ui| looks(ui, look)));
            grid.cell(|ui| Card::new("Try the smallest app").show(ui, |ui| self.hello(ui)));
        });
        let [new, dependencies] = commands();
        Grid::new().min_width(CARD).show(ui, |grid| {
            grid.cell(|ui| code_card(ui, "1. Make an app", &new));
            grid.cell(|ui| code_card(ui, "Or add these to yours, in Cargo.toml", &dependencies));
        });
        ui.weak("eframe opens the window, and egui comes with it. viewr needs no other crates.");
        ui.add_space(t.gap());
        code_card(ui, "2. The whole of the smallest app, in src/main.rs", &hello());
        ui.weak("3. Start it with cargo run. Then take what you need from the components on the left.");
    }

    /// What the smallest app draws.
    fn hello(&mut self, ui: &mut Ui) {
        TextInput::new(&mut self.name).hint("Your name").show(ui);
        if ui.add_enabled(!self.name.is_empty(), Button::new("Greet").primary()).clicked() {
            notify(ui.ctx(), Status::Ok, format!("Hello, {}!", self.name));
        }
        ui.weak("Its code is below.");
    }
}

/// Every style and palette, each on a button that is drawn with it.
fn looks(ui: &mut Ui, look: &mut Look) {
    ui.horizontal_wrapped(|ui| {
        for style in Style::ALL {
            let on = style == look.style;
            if Button::new(style.name.clone()).style(style.clone()).pressed(on).show(ui).clicked() {
                look.style = style;
            }
        }
    });
    ui.horizontal_wrapped(|ui| {
        for palette in Palette::ALL {
            if Button::new(palette.name.clone()).primary().palette(palette.clone()).show(ui).clicked() {
                look.palette = palette;
            }
        }
    });
    ui.weak("A theme holds for the app, for a section or for one component, and the nearest one wins.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_found() {
        assert_eq!(version().split('.').count(), 3);
        assert_eq!(short("1.2.3"), "1.2");
        assert_eq!(commands()[1].matches(char::is_numeric).count(), 5, "{:?}", commands());
        assert!(hello().starts_with("use eframe") && hello().contains("fn main"));
    }
}
