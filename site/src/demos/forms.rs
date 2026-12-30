use super::{Demo, Length, Own, field, text};
use crate::code::{Chain, function, with};
use viewr::{Checkbox, Dropdown, FormField, NumberInput, Radio, RangeSlider, Slider, Switch, TextInput, egui::Ui};

pub struct CheckboxDemo {
    on: bool,
    label: String,
    half: bool,
    disabled: bool,
    tooltip: String,
    own: Own,
}

impl Default for CheckboxDemo {
    fn default() -> Self {
        Self { on: true, label: "Send a summary".into(), half: false, disabled: false, tooltip: String::new(), own: Own::default() }
    }
}

impl Demo for CheckboxDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let mut checkbox = Checkbox::new(&mut self.on, self.label.clone());
        let mut code = Chain::new(format!("Checkbox::new(on, {:?})", self.label));
        with!(checkbox, code;
            self.half => half(true);
            !self.tooltip.is_empty() => tooltip(self.tooltip.clone());
        );
        own!(checkbox, code, self.own);
        if ui.add_enabled(!self.disabled, checkbox).changed() {
            self.half = false;
        }
        function("", "draw", &["ui: &mut egui::Ui", "on: &mut bool"], &code.drawn(4, "checkbox", self.disabled))
    }

    fn options(&mut self, ui: &mut Ui) {
        text(ui, "Text", &mut self.label);
        Switch::new(&mut self.half, "Half ticked").tooltip("For one that stands for several, of which some are on").show(ui);
        Switch::new(&mut self.disabled, "Disabled").show(ui);
        text(ui, "Tooltip", &mut self.tooltip);
        self.own.options(ui);
    }
}

pub struct SwitchDemo {
    on: bool,
    label: String,
    disabled: bool,
    tooltip: String,
    own: Own,
}

impl Default for SwitchDemo {
    fn default() -> Self {
        Self { on: true, label: "Active".into(), disabled: false, tooltip: String::new(), own: Own::default() }
    }
}

impl Demo for SwitchDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let mut switch = Switch::new(&mut self.on, self.label.clone());
        let mut code = Chain::new(format!("Switch::new(on, {:?})", self.label));
        with!(switch, code; !self.tooltip.is_empty() => tooltip(self.tooltip.clone()););
        own!(switch, code, self.own);
        ui.add_enabled(!self.disabled, switch);
        function("", "draw", &["ui: &mut egui::Ui", "on: &mut bool"], &code.drawn(4, "switch", self.disabled))
    }

    fn options(&mut self, ui: &mut Ui) {
        text(ui, "Text", &mut self.label);
        Switch::new(&mut self.disabled, "Disabled").show(ui);
        text(ui, "Tooltip", &mut self.tooltip);
        self.own.options(ui);
    }
}

pub struct RadioDemo {
    size: u32,
    row: bool,
    disabled: bool,
    tooltip: String,
    own: Own,
}

impl Default for RadioDemo {
    fn default() -> Self {
        Self { size: 20, row: false, disabled: false, tooltip: String::new(), own: Own::default() }
    }
}

impl RadioDemo {
    fn radios(&mut self, ui: &mut Ui) -> Chain {
        let mut code = Chain::new("Radio::new(size, option, format!(\"{option} rows\"))");
        for option in [10, 20, 50] {
            let mut radio = Radio::new(&mut self.size, option, format!("{option} rows"));
            code = Chain::new("Radio::new(size, option, format!(\"{option} rows\"))");
            with!(radio, code; !self.tooltip.is_empty() => tooltip(self.tooltip.clone()););
            own!(radio, code, self.own);
            ui.add_enabled(!self.disabled, radio);
        }
        code
    }
}

impl Demo for RadioDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let code = if self.row { ui.horizontal_wrapped(|ui| self.radios(ui)).inner } else { self.radios(ui) };
        let indent = if self.row { 8 } else { 4 };
        let space = " ".repeat(indent);
        let options = format!("{space}for option in [10, 20, 50] {{\n{}{space}}}\n", code.drawn(indent + 4, "radio", self.disabled));
        let body = if self.row { format!("    ui.horizontal_wrapped(|ui| {{\n{options}    }});\n") } else { options };
        function("", "draw", &["ui: &mut egui::Ui", "size: &mut u32"], &body)
    }

    fn options(&mut self, ui: &mut Ui) {
        Switch::new(&mut self.row, "Side by side").show(ui);
        Switch::new(&mut self.disabled, "Disabled").show(ui);
        text(ui, "Tooltip", &mut self.tooltip);
        self.own.options(ui);
    }
}

/// How far apart the values of a slider are.
fn step(ui: &mut Ui, step: &mut Option<f64>, steps: &[Option<f64>]) {
    let name = |step: &Option<f64>| step.map_or("Any value".into(), |step| step.to_string());
    field(ui, "Step", |ui| Dropdown::new(step, steps, name).show(ui));
}

pub struct SliderDemo {
    volume: f32,
    step: Option<f64>,
    disabled: bool,
    tooltip: String,
    width: Length,
    own: Own,
}

impl Default for SliderDemo {
    fn default() -> Self {
        let width = Length { on: true, points: 260.0 };
        Self { volume: 0.6, step: None, disabled: false, tooltip: String::new(), width, own: Own::default() }
    }
}

impl Demo for SliderDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let mut slider = Slider::new(&mut self.volume, 0.0..=1.0);
        let mut code = Chain::new("Slider::new(volume, 0.0..=1.0)");
        with!(slider, code;
            self.step.is_some() => step(self.step.unwrap_or_default());
            !self.tooltip.is_empty() => tooltip(self.tooltip.clone());
            self.width.on => width(self.width.points);
        );
        own!(slider, code, self.own);
        ui.add_enabled(!self.disabled, slider);
        function("", "draw", &["ui: &mut egui::Ui", "volume: &mut f32"], &code.drawn(4, "slider", self.disabled))
    }

    fn options(&mut self, ui: &mut Ui) {
        step(ui, &mut self.step, &[None, Some(0.05), Some(0.1), Some(0.25)]);
        Switch::new(&mut self.disabled, "Disabled").show(ui);
        text(ui, "Tooltip", &mut self.tooltip);
        self.width.option(ui, "Its own width", 120.0..=400.0);
        self.own.options(ui);
    }
}

pub struct RangeSliderDemo {
    from: u32,
    to: u32,
    step: Option<f64>,
    disabled: bool,
    tooltip: String,
    width: Length,
    own: Own,
}

impl Default for RangeSliderDemo {
    fn default() -> Self {
        let width = Length { on: true, points: 260.0 };
        Self { from: 20, to: 70, step: None, disabled: false, tooltip: String::new(), width, own: Own::default() }
    }
}

impl Demo for RangeSliderDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let mut slider = RangeSlider::new(&mut self.from, &mut self.to, 0..=100);
        let mut code = Chain::new("RangeSlider::new(from, to, 0..=100)");
        with!(slider, code;
            self.step.is_some() => step(self.step.unwrap_or_default());
            !self.tooltip.is_empty() => tooltip(self.tooltip.clone());
            self.width.on => width(self.width.points);
        );
        own!(slider, code, self.own);
        ui.add_enabled(!self.disabled, slider);
        function("", "draw", &["ui: &mut egui::Ui", "from: &mut u32", "to: &mut u32"], &code.drawn(4, "slider", self.disabled))
    }

    fn options(&mut self, ui: &mut Ui) {
        step(ui, &mut self.step, &[None, Some(5.0), Some(10.0), Some(25.0)]);
        Switch::new(&mut self.disabled, "Disabled").show(ui);
        text(ui, "Tooltip", &mut self.tooltip);
        self.width.option(ui, "Its own width", 120.0..=400.0);
        self.own.options(ui);
    }
}

pub struct NumberInputDemo {
    weight: f64,
    limited: bool,
    step: Option<f64>,
    decimals: Option<usize>,
    unit: String,
    buttons: bool,
    disabled: bool,
    width: Length,
    own: Own,
}

impl Default for NumberInputDemo {
    fn default() -> Self {
        Self {
            weight: 2.5,
            limited: true,
            step: Some(0.5),
            decimals: None,
            unit: "kg".into(),
            buttons: true,
            disabled: false,
            width: Length { on: true, points: 180.0 },
            own: Own::default(),
        }
    }
}

impl Demo for NumberInputDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let mut input = NumberInput::new(&mut self.weight);
        let mut code = Chain::new("NumberInput::new(weight)");
        with!(input, code;
            self.limited => range(0.0..=100.0);
            self.step.is_some() => step(self.step.unwrap_or_default());
            self.decimals.is_some() => decimals(self.decimals.unwrap_or_default());
            !self.unit.is_empty() => unit(self.unit.clone());
            !self.buttons => buttons(false);
            self.width.on => width(self.width.points);
        );
        own!(input, code, self.own);
        ui.add_enabled(!self.disabled, input);
        function("", "draw", &["ui: &mut egui::Ui", "weight: &mut f64"], &code.drawn(4, "input", self.disabled))
    }

    fn options(&mut self, ui: &mut Ui) {
        Switch::new(&mut self.limited, "From 0 to 100").show(ui);
        let name = |step: &Option<f64>| step.map_or("The usual".into(), |step| step.to_string());
        field(ui, "Step", |ui| Dropdown::new(&mut self.step, &[None, Some(0.5), Some(1.0), Some(10.0)], name).show(ui));
        let name = |decimals: &Option<usize>| decimals.map_or("As many as it has".into(), |n| n.to_string());
        field(ui, "Digits after the point", |ui| Dropdown::new(&mut self.decimals, &[None, Some(0), Some(1), Some(2)], name).show(ui));
        text(ui, "Unit", &mut self.unit);
        Switch::new(&mut self.buttons, "Buttons for less and more").show(ui);
        Switch::new(&mut self.disabled, "Disabled").show(ui);
        self.width.option(ui, "Its own width", 120.0..=400.0);
        self.own.options(ui);
    }
}

pub struct FormFieldDemo {
    email: String,
    label: String,
    help: String,
    checked: bool,
    own: Own,
}

impl Default for FormFieldDemo {
    fn default() -> Self {
        let help = "Only used to send you receipts".into();
        Self { email: "ada".into(), label: "E-mail".into(), help, checked: true, own: Own::default() }
    }
}

const PROBLEM: &str = "An address has an @ in it";

impl Demo for FormFieldDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let problem = (!self.email.contains('@')).then_some(PROBLEM);
        let mut form_field = FormField::new(self.label.clone());
        let mut code = Chain::new(format!("FormField::new({:?})", self.label));
        with!(form_field, code;
            !self.help.is_empty() => help(self.help.clone());
            self.checked => error(problem => "problem");
        );
        own!(form_field, code, self.own);
        form_field.show(ui, |ui| TextInput::new(&mut self.email).show(ui));

        let problem = format!("    let problem = (!email.contains('@')).then_some({PROBLEM:?});\n");
        let mut body = if self.checked { problem } else { String::new() };
        body += &code.statement(4, "let field = ", "", ";");
        body += "    field.show(ui, |ui| TextInput::new(email).show(ui));\n";
        function("", "draw", &["ui: &mut egui::Ui", "email: &mut String"], &body)
    }

    fn options(&mut self, ui: &mut Ui) {
        text(ui, "Name", &mut self.label);
        text(ui, "Help", &mut self.help);
        Switch::new(&mut self.checked, "Error without an @").show(ui);
        self.own.options(ui);
    }
}

#[cfg(test)]
mod all {
    use super::{super::*, *};

    const WIDTH: f32 = 240.0;

    impl CheckboxDemo {
        pub fn all() -> Vec<Self> {
            let make = |on: &dyn Fn(u32) -> bool| Self {
                half: on(0),
                disabled: on(1),
                tooltip: some(on(2), "Every Monday"),
                own: Own::some(on(3)),
                ..Self::default()
            };
            each(4, make)
        }
    }
    impl SwitchDemo {
        pub fn all() -> Vec<Self> {
            each(3, |on| Self { disabled: on(0), tooltip: some(on(1), "Every Monday"), own: Own::some(on(2)), ..Self::default() })
        }
    }
    impl RadioDemo {
        pub fn all() -> Vec<Self> {
            let make = |on: &dyn Fn(u32) -> bool| Self {
                row: on(0),
                disabled: on(1),
                tooltip: some(on(2), "In a page"),
                own: Own::some(on(3)),
                ..Self::default()
            };
            each(4, make)
        }
    }
    impl SliderDemo {
        pub fn all() -> Vec<Self> {
            let make = |on: &dyn Fn(u32) -> bool| Self {
                step: on(0).then_some(0.25),
                disabled: on(1),
                tooltip: some(on(2), "Loudness"),
                width: Length { on: on(3), points: WIDTH },
                own: Own::some(on(4)),
                ..Self::default()
            };
            each(5, make)
        }
    }
    impl RangeSliderDemo {
        pub fn all() -> Vec<Self> {
            let make = |on: &dyn Fn(u32) -> bool| Self {
                step: on(0).then_some(5.0),
                disabled: on(1),
                tooltip: some(on(2), "Price"),
                width: Length { on: on(3), points: WIDTH },
                own: Own::some(on(4)),
                ..Self::default()
            };
            each(5, make)
        }
    }
    impl NumberInputDemo {
        pub fn all() -> Vec<Self> {
            let make = |on: &dyn Fn(u32) -> bool| Self {
                limited: on(0),
                step: on(1).then_some(0.5),
                decimals: on(2).then_some(2),
                unit: some(on(3), "kg"),
                buttons: on(4),
                disabled: on(5),
                width: Length { on: on(6), points: WIDTH },
                own: Own::some(on(0) && on(3)),
                ..Self::default()
            };
            each(7, make)
        }
    }
    impl FormFieldDemo {
        pub fn all() -> Vec<Self> {
            each(3, |on| Self { help: some(on(0), "Help"), checked: on(1), own: Own::some(on(2)), ..Self::default() })
        }
    }
}
