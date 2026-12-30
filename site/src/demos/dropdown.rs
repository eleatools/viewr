use super::{Demo, Length, Own, text};
use crate::code::{Chain, function, with};
use viewr::{Dropdown, Switch, egui::Ui};

const CITIES: [&str; 6] = ["Athens", "Berlin", "Dublin", "Lisbon", "Paris", "Vienna"];

#[derive(Clone)]
pub struct DropdownDemo {
    city: &'static str,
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
        let mut dropdown = Dropdown::new(&mut self.city, &CITIES, |city| city.to_string());
        let mut code = Chain::new("Dropdown::new(city, &cities, |city| city.to_string())");
        with!(dropdown, code;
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
            body += "        // Another city was chosen.\n    }\n";
        }
        function("", "draw", &["ui: &mut egui::Ui", "city: &mut &'static str"], &body)
    }

    fn options(&mut self, ui: &mut Ui) {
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
            for bits in 0..16 {
                let on = |bit: u32| bits >> bit & 1 == 1;
                all.push(Self {
                    own: own.clone(),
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
