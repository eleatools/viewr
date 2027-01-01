use super::{Demo, Length, Own, text};
use crate::code::{Chain, function, with};
use viewr::{Dropdown, Switch, egui::Ui};

const CITIES: [&str; 6] = ["Athens", "Berlin", "Dublin", "Lisbon", "Paris", "Vienna"];

#[derive(Clone)]
pub struct DropdownDemo {
    city: &'static str,
    /// Those picked when there can be more than one.
    several: Vec<&'static str>,
    many: bool,
    search: bool,
    hint: String,
    disabled: bool,
    tooltip: String,
    width: Length,
    own: Own,
}

impl Default for DropdownDemo {
    fn default() -> Self {
        Self {
            city: "Lisbon",
            several: vec!["Lisbon", "Athens"],
            many: false,
            search: true,
            hint: "Search".into(),
            disabled: false,
            tooltip: String::new(),
            width: Length { on: true, points: 220.0 },
            own: Own::default(),
        }
    }
}

impl Demo for DropdownDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let (mut dropdown, start) = if self.many {
            (Dropdown::many(&mut self.several, &CITIES, |city| city.to_string()), "many(chosen")
        } else {
            (Dropdown::new(&mut self.city, &CITIES, |city| city.to_string()), "new(city")
        };
        let mut code = Chain::new(format!("Dropdown::{start}, &cities, |city| city.to_string())"));
        with!(dropdown, code;
            self.many => hint("No cities");
            self.search => search(self.hint.clone());
            !self.tooltip.is_empty() => tooltip(self.tooltip.clone());
            self.width.on => width(self.width.points);
        );
        own!(dropdown, code, self.own);
        ui.add_enabled(!self.disabled, dropdown);

        let mut body = format!("    let cities = {CITIES:?};\n");
        if self.disabled {
            body += &(code.statement(4, "let dropdown = ", "", ";") + "    ui.add_enabled(false, dropdown);\n");
        } else {
            body += &(code.statement(4, "let dropdown = ", "", ";") + "    if dropdown.show(ui).changed() {\n");
            body += if self.many {
                "        // A city was picked, or left out.\n    }\n"
            } else {
                "        // Another city was chosen.\n    }\n"
            };
        }
        let value = if self.many { "chosen: &mut Vec<&'static str>" } else { "city: &mut &'static str" };
        function("", "draw", &["ui: &mut egui::Ui", value], &body)
    }

    fn options(&mut self, ui: &mut Ui) {
        Switch::new(&mut self.many, "Several can be picked").show(ui);
        Switch::new(&mut self.search, "Can be searched").show(ui);
        if self.search {
            text(ui, "Hint of the search", &mut self.hint);
        }
        Switch::new(&mut self.disabled, "Disabled").show(ui);
        text(ui, "Tooltip", &mut self.tooltip);
        self.width.option(ui, "Its own width", 120.0..=400.0);
        self.own.options(ui);
    }
}

#[cfg(test)]
impl DropdownDemo {
    pub fn all() -> Vec<Self> {
        let mut all = vec![];
        for own in Own::all() {
            for bits in 0..32 {
                let on = |bit: u32| bits >> bit & 1 == 1;
                all.push(Self {
                    own: own.clone(),
                    many: on(4),
                    search: on(0),
                    disabled: on(1),
                    tooltip: if on(2) { "Where it is sent".into() } else { String::new() },
                    width: Length { on: on(3), points: 220.0 },
                    ..Self::default()
                });
            }
        }
        all
    }
}
