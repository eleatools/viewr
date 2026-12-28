//! Making a look of your own: a palette from three colours, a style from another one, sizes, and where each applies.
//!
//!     cargo run --example themes

use eframe::egui::{self, Color32, Ui};
use viewr::{
    Button, Card, Checkbox, Dialog, Field, Grid, Page, Palette, Progress, Slider, Style, Switch, TabBar, Tabs, TextInput, Theme, install,
    theme_scope,
};

/// The theme of the app.
fn harbour() -> Theme {
    // The background, the text and the accent. The other colours are worked out from them, and each can be changed after.
    let mut palette =
        Palette::new("Harbour", Color32::from_rgb(18, 24, 38), Color32::from_rgb(228, 232, 240), Color32::from_rgb(255, 176, 84));
    palette.ok = Color32::from_rgb(120, 210, 160);

    // A style starts from the nearest one and changes what differs.
    let style = Style::SOFT.named("Harbour").with(|s| {
        s.corner = 5.0;
        s.border = 1.0;
        s.field = Field::Boxed;
        s.tabs = TabBar::Line;
        s.hover = 1.5;
    });

    // The sizes that components have unless they are given their own.
    Theme::new(style, palette).sizes(|s| {
        s.dialog_width = 340.0;
        s.cell_width = 260.0;
    })
}

struct App {
    name: String,
    on: bool,
    amount: f32,
    tab: &'static str,
    asking: bool,
}

impl App {
    /// It names no theme, so it is drawn in the one of the place it is in.
    fn form(&mut self, ui: &mut Ui) {
        Tabs::new(&mut self.tab, &["One", "Two"], |s| s.to_string()).show(ui);
        TextInput::new(&mut self.name).hint("Name").show(ui);
        Checkbox::new(&mut self.on, "Checkbox").show(ui);
        Switch::new(&mut self.on, "Switch").show(ui);
        Slider::new(&mut self.amount, 0.0..=1.0).show(ui);
        Progress::new(self.amount).show(ui);
        ui.horizontal_wrapped(|ui| {
            self.asking |= Button::new("Ask").primary().show(ui).clicked();
            Button::new("Other").show(ui);
        });
    }

    fn contents(&mut self, ui: &mut Ui) {
        Grid::new().show(ui, |grid| {
            grid.cell(|ui| Card::new("The app's theme").show(ui, |ui| self.form(ui)));

            // A section with a style of its own. It keeps the app's colours, which it does not name.
            let technical = |t: Theme| t.style(Style::TECHNICAL);
            grid.cell(|ui| theme_scope(ui, technical, |ui| Card::new("A section").show(ui, |ui| self.form(ui))));

            // A card passes its theme on to what is in it.
            let light =
                Palette::new("Paper", Color32::from_rgb(244, 240, 232), Color32::from_rgb(40, 36, 30), Color32::from_rgb(150, 60, 40));
            grid.cell(|ui| Card::new("One card").palette(light).show(ui, |ui| self.form(ui)));

            grid.cell(|ui| {
                Card::new("Single components").show(ui, |ui| {
                    Button::new("An accent of its own").primary().accent(Color32::from_rgb(110, 200, 190)).show(ui);
                    Button::new("A style of its own").style(Style::RAISED).show(ui);
                    Progress::new(self.amount).style(Style::TECHNICAL).show(ui);
                    // egui's own widgets follow the theme too.
                    let _ = ui.button("A button of egui");
                });
            });
        });
        if self.asking && Dialog::new("As wide as the theme says").text("340 points, set once for the app.").show(ui).is_some() {
            self.asking = false;
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        Page::new().show(ui, |ui| self.contents(ui));
    }
}

fn main() -> eframe::Result {
    let viewport = egui::ViewportBuilder::default().with_inner_size([900.0, 600.0]).with_min_inner_size([340.0, 300.0]);
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(
        "Themes",
        options,
        Box::new(|cc| {
            install(&cc.egui_ctx, harbour());
            Ok(Box::new(App { name: String::new(), on: true, amount: 0.6, tab: "One", asking: false }))
        }),
    )
}
