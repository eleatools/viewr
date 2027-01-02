//! A page for each component.

/// Gives a component what it has of its own, and writes that in its code.
macro_rules! own {
    ($component:ident, $code:ident, $own:expr) => {
        crate::code::with!($component, $code;
            $own.style.is_some() => style($own.style() => $own.style_code());
            $own.accent => accent($crate::demos::ACCENT => $crate::demos::ACCENT_CODE);
        );
    };
}

mod actions;
mod button;
mod data_colors;
mod desktop;
mod dropdown;
mod forms;
mod look;
mod messages;
mod palette;
mod parts;
mod showing;
mod structure;
mod table;
mod text_input;

pub use look::Look;
pub use parts::{GROUPS, PARTS};

use viewr::{
    Dropdown, FormField, Slider, Status, Style, Switch, TextInput,
    egui::{Color32, Response, Ui},
};

/// A component with its options.
pub trait Demo {
    /// Draws the component as the options have it, and returns the code that does.
    fn show(&mut self, ui: &mut Ui) -> String;
    /// Whether it stands on the page itself, as a card in a card is hard to see.
    fn on_page(&self) -> bool {
        false
    }
    /// Draws the options.
    fn options(&mut self, ui: &mut Ui);
}

/// What every component can have of its own, whatever the theme around it.
#[derive(Clone, Default)]
pub struct Own {
    style: Option<Style>,
    accent: bool,
}

/// The accent of a component with its own, and how it is written.
const ACCENT: Color32 = Color32::from_rgb(214, 112, 48);
const ACCENT_CODE: &str = "Color32::from_rgb(214, 112, 48)";

impl Own {
    fn options(&mut self, ui: &mut Ui) {
        let styles: Vec<Option<Style>> = [None].into_iter().chain(Style::ALL.map(Some)).collect();
        let name = |style: &Option<Style>| style.as_ref().map_or("Like the app".into(), |s| s.name.to_string());
        field(ui, "Its own style", |ui| Dropdown::new(&mut self.style, &styles, name).show(ui));
        Switch::new(&mut self.accent, "Its own accent").show(ui);
    }
    fn style(&self) -> Style {
        self.style.clone().unwrap_or(Style::SOFT)
    }
    fn style_code(&self) -> String {
        constant("Style", &self.style().name)
    }
    #[cfg(test)]
    fn some(on: bool) -> Self {
        if on { Self { style: Some(Style::TECHNICAL), accent: true } } else { Self::default() }
    }
    #[cfg(test)]
    fn all() -> [Self; 3] {
        [Self::default(), Self { style: Some(Style::TECHNICAL), accent: false }, Self { style: Some(Style::RAISED), accent: true }]
    }
}

/// How a built-in style or palette is written: `Teal dark` is `Palette::TEAL_DARK`.
fn constant(of: &str, name: &str) -> String {
    format!("{of}::{}", name.to_uppercase().replace(' ', "_"))
}

fn field(ui: &mut Ui, label: &str, component: impl FnOnce(&mut Ui) -> Response) {
    FormField::new(label).show(ui, component);
}

fn text(ui: &mut Ui, label: &str, value: &mut String) {
    field(ui, label, |ui| TextInput::new(value).show(ui));
}

const STATUSES: [Status; 4] = [Status::Info, Status::Ok, Status::Warn, Status::Error];

/// The same for a component that can have none.
fn maybe_status(ui: &mut Ui, status: &mut Option<Status>) {
    let all: Vec<Option<Status>> = [None].into_iter().chain(STATUSES.map(Some)).collect();
    let name = |status: &Option<Status>| status.map_or("None".into(), |s| format!("{s:?}"));
    field(ui, "Status", |ui| Dropdown::new(status, &all, name).show(ui));
}

fn status(ui: &mut Ui, status: &mut Status) {
    field(ui, "Status", |ui| Dropdown::new(status, &STATUSES, |s| format!("{s:?}")).show(ui));
}

/// What stands in the options of a component that has none.
fn no_options(ui: &mut Ui) {
    ui.weak("It has no options. It follows the theme.");
}

/// One for each way in which this many questions can be answered.
#[cfg(test)]
fn each<D>(questions: u32, make: impl Fn(&dyn Fn(u32) -> bool) -> D) -> Vec<D> {
    (0..1u32 << questions).map(|bits| make(&|question| bits >> question & 1 == 1)).collect()
}

/// This text, or none.
#[cfg(test)]
fn some(on: bool, text: &str) -> String {
    if on { text.into() } else { String::new() }
}

/// A width that a component has only when it is switched on.
#[derive(Clone)]
struct Length {
    on: bool,
    points: f32,
}

impl Length {
    fn option(&mut self, ui: &mut Ui, label: &str, range: std::ops::RangeInclusive<f32>) {
        Switch::new(&mut self.on, label).show(ui);
        if self.on {
            Slider::new(&mut self.points, range).step(10.0).show(ui);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::Path, process::Command};
    use viewr::egui::{Context, RawInput};

    /// Draws this, and returns its code.
    fn code(ctx: &Context, mut demo: Box<dyn Demo>) -> String {
        let mut code = String::new();
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            code = demo.show(ui);
            demo.options(ui);
        });
        out.textures_delta.clear();
        code
    }

    /// The code beside a component is copied into programs, so all of it has to build, without a warning.
    #[test]
    fn code_builds() {
        let ctx = Context::default();
        viewr::install(&ctx, viewr::Theme::default());
        let mut all: Vec<String> = Look::all().into_iter().map(|look| code(&ctx, Box::new(look))).collect();
        for part in &PARTS {
            let codes: Vec<String> = (part.all)().into_iter().map(|demo| code(&ctx, demo)).collect();
            assert!(!codes.is_empty(), "{} has none", part.name);
            all.extend(codes);
        }
        all.sort_unstable();
        all.dedup();
        assert!(all.len() > 200, "only {} kinds of code", all.len());

        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let dir = root.join("target/shown-code");
        fs::create_dir_all(dir.join("src")).unwrap();
        let manifest = "[package]\nname = \"shown-code\"\nedition = \"2024\"\n\n[workspace]\n\n[dependencies]\nviewr = { path = \"../../..\", features = [\"file-picker\"] }\n";
        fs::write(dir.join("Cargo.toml"), manifest).unwrap();
        fs::copy(root.join("Cargo.lock"), dir.join("Cargo.lock")).unwrap();
        let modules: String = all.iter().enumerate().map(|(i, code)| format!("pub mod code_{i} {{\n{code}}}\n")).collect();
        // The functions are for the program to call.
        fs::write(dir.join("src/lib.rs"), format!("#![deny(warnings)]\n#![allow(dead_code)]\n{modules}")).unwrap();
        let cargo = Command::new(env!("CARGO")).args(["check", "--quiet", "--offline"]).current_dir(&dir).output().unwrap();
        assert!(cargo.status.success(), "{}", String::from_utf8_lossy(&cargo.stderr));
    }
}
