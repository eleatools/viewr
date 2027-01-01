use super::{Demo, Length, Own, field, text};
use crate::code::{Chain, function, with};
use viewr::{Dropdown, Slider, Switch, TextInput, egui::Ui};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Holds {
    Line,
    Lines,
    Password,
}

#[derive(Clone)]
pub struct TextInputDemo {
    value: String,
    hint: String,
    holds: Holds,
    lines: usize,
    reveal: bool,
    clear: bool,
    unit: String,
    suggestions: bool,
    needed: bool,
    disabled: bool,
    width: Length,
    own: Own,
}

impl Default for TextInputDemo {
    fn default() -> Self {
        Self {
            value: String::new(),
            hint: "Project name".into(),
            holds: Holds::Line,
            lines: 4,
            reveal: true,
            clear: true,
            unit: String::new(),
            suggestions: false,
            needed: false,
            disabled: false,
            width: Length { on: true, points: 260.0 },
            own: Own::default(),
        }
    }
}

const SUGGESTED: [&str; 5] = ["Atlas", "Beacon", "Harbour", "Lantern", "Lighthouse"];
const PROBLEM: &str = "This cannot be empty";

impl Demo for TextInputDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let password = self.holds == Holds::Password;
        let problem = self.value.is_empty().then_some(PROBLEM);
        let mut input = TextInput::new(&mut self.value);
        let mut code = Chain::new("TextInput::new(value)");
        with!(input, code;
            !self.hint.is_empty() => hint(self.hint.clone());
            self.holds == Holds::Lines => lines(self.lines);
            password && !self.reveal => password();
            password && self.reveal => reveal("Show the password");
            self.clear => clear("Clear");
            !self.unit.is_empty() => unit(self.unit.clone());
            self.suggestions && self.holds == Holds::Line => suggestions(&SUGGESTED => "&names");
            self.needed => error(problem => "problem");
            self.width.on => width(self.width.points);
        );
        own!(input, code, self.own);
        ui.add_enabled(!self.disabled, input);

        let mut body = String::new();
        if self.suggestions && self.holds == Holds::Line {
            body += &format!("    let names = {SUGGESTED:?};\n");
        }
        if self.needed {
            body += &format!("    let problem = value.is_empty().then_some({PROBLEM:?});\n");
        }
        if self.disabled {
            body += &(code.statement(4, "let input = ", "", ";") + "    ui.add_enabled(false, input);\n");
        } else {
            body += &code.statement(4, "", ".show(ui)", ";");
        }
        function("", "draw", &["ui: &mut egui::Ui", "value: &mut String"], &body)
    }

    fn options(&mut self, ui: &mut Ui) {
        let name = |holds: &Holds| match holds {
            Holds::Line => "One line".into(),
            Holds::Lines => "Several lines".into(),
            Holds::Password => "A password".into(),
        };
        field(ui, "Holds", |ui| Dropdown::new(&mut self.holds, &[Holds::Line, Holds::Lines, Holds::Password], name).show(ui));
        match self.holds {
            Holds::Line => _ = Switch::new(&mut self.suggestions, "Suggestions").show(ui),
            Holds::Lines => field(ui, "Lines", |ui| Slider::new(&mut self.lines, 2..=10).show(ui)),
            Holds::Password => _ = Switch::new(&mut self.reveal, "Button that shows it").show(ui),
        }
        text(ui, "Hint", &mut self.hint);
        text(ui, "Unit", &mut self.unit);
        Switch::new(&mut self.clear, "Button that empties it").show(ui);
        Switch::new(&mut self.needed, "Error while empty").show(ui);
        Switch::new(&mut self.disabled, "Disabled").show(ui);
        self.width.option(ui, "Its own width", 120.0..=400.0);
        self.own.options(ui);
    }
}

#[cfg(test)]
impl TextInputDemo {
    pub fn all() -> Vec<Self> {
        let mut all = vec![];
        for holds in [Holds::Line, Holds::Lines, Holds::Password] {
            for own in Own::all() {
                for bits in 0..128 {
                    let on = |bit: u32| bits >> bit & 1 == 1;
                    all.push(Self {
                        holds,
                        own: own.clone(),
                        hint: if on(0) { "Name".into() } else { String::new() },
                        reveal: on(1),
                        clear: on(1),
                        unit: if on(2) { "kg".into() } else { String::new() },
                        suggestions: on(6),
                        needed: on(3),
                        disabled: on(4),
                        width: Length { on: on(5), points: 260.0 },
                        ..Self::default()
                    });
                }
            }
        }
        all
    }
}
