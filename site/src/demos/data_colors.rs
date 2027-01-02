use super::{ACCENT, ACCENT_CODE, Demo, field};
use crate::code::function;
use viewr::{
    DataColors, Radio, Slider, Switch, Theme, contrast,
    egui::{Frame, Sense, Ui, vec2},
    theme,
};

const NAMES: [&str; 12] =
    ["Rent", "Food", "Travel", "Books", "Music", "Garden", "Repairs", "Gifts", "Energy", "Phone", "Sport", "Insurance"];
/// How many cells there are for amounts from 0 to 1.
const CELLS: usize = 11;

#[derive(Clone, Copy, PartialEq)]
enum Of {
    Categories,
    Amounts,
}

pub struct DataColorsDemo {
    of: Of,
    count: usize,
    accent: bool,
}

impl Default for DataColorsDemo {
    fn default() -> Self {
        Self { of: Of::Categories, count: DataColors::SERIES, accent: false }
    }
}

const CATEGORIES: &str = "    for (i, name) in names.iter().enumerate() {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
            ui.painter().rect_filled(rect, 3.0, colors.series(i));
            ui.label(*name);
        });
    }
";

const AMOUNTS: &str = "    ui.horizontal_wrapped(|ui| {
        for amount in amounts {
            let fill = colors.heat(*amount);
            // Whichever is easier to read on it.
            let (a, b) = (t.palette.text, t.palette.bg);
            let text = if viewr::contrast(a, fill) > viewr::contrast(b, fill) { a } else { b };
            egui::Frame::new().fill(fill).inner_margin(8.0).show(ui, |ui| {
                ui.colored_label(text, format!(\"{:.0} %\", amount * 100.0));
            });
        }
    });
";

impl Demo for DataColorsDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let mut t = Theme::clone(&theme(ui));
        let mut code = String::from("viewr::theme(ui)");
        if self.accent {
            t = t.accent(ACCENT);
            code = format!("Theme::clone(&{code}).accent({ACCENT_CODE})");
        }
        let body = format!("    let t = {code};\n    let colors = DataColors::new(&t);\n");
        let colors = DataColors::new(&t);
        match self.of {
            Of::Categories => {
                for (i, name) in NAMES.iter().take(self.count).enumerate() {
                    ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                        ui.painter().rect_filled(rect, 3.0, colors.series(i));
                        ui.label(*name);
                    });
                }
                function("", "draw", &["ui: &mut egui::Ui", "names: &[&str]"], &(body + CATEGORIES))
            }
            Of::Amounts => {
                ui.horizontal_wrapped(|ui| {
                    for i in 0..CELLS {
                        let amount = i as f32 / (CELLS - 1) as f32;
                        let fill = colors.heat(amount);
                        let (a, b) = (t.palette.text, t.palette.bg);
                        let text = if contrast(a, fill) > contrast(b, fill) { a } else { b };
                        Frame::new().fill(fill).inner_margin(8.0).show(ui, |ui| {
                            ui.colored_label(text, format!("{:.0} %", amount * 100.0));
                        });
                    }
                });
                function("", "draw", &["ui: &mut egui::Ui", "amounts: &[f32]"], &(body + AMOUNTS))
            }
        }
    }

    fn options(&mut self, ui: &mut Ui) {
        Radio::new(&mut self.of, Of::Categories, "Categories").show(ui);
        Radio::new(&mut self.of, Of::Amounts, "Amounts").show(ui);
        if self.of == Of::Categories {
            field(ui, "How many", |ui| Slider::new(&mut self.count, 1..=NAMES.len()).show(ui));
            ui.weak(format!("The colours repeat after {}.", DataColors::SERIES));
        }
        Switch::new(&mut self.accent, "Its own accent").show(ui);
    }
}

#[cfg(test)]
mod all {
    use super::{super::each, *};

    impl DataColorsDemo {
        pub fn all() -> Vec<Self> {
            each(2, |on| Self { of: if on(0) { Of::Amounts } else { Of::Categories }, accent: on(1), ..Self::default() })
        }
    }
}
