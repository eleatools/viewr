use super::{Demo, Own, field, text};
use crate::code::{Chain, function, with};
use viewr::{Button, ButtonKind, Dropdown, Status, Switch, egui::Ui, notify};

const KINDS: [ButtonKind; 4] = [ButtonKind::Primary, ButtonKind::Secondary, ButtonKind::Quiet, ButtonKind::Danger];
const ICONS: [&str; 4] = ["", "★", "↺", "⚙"];

#[derive(Clone)]
pub struct ButtonDemo {
    label: String,
    kind: ButtonKind,
    icon: &'static str,
    only_icon: bool,
    stays: bool,
    on: bool,
    busy: bool,
    disabled: bool,
    tooltip: String,
    own: Own,
}

impl Default for ButtonDemo {
    fn default() -> Self {
        Self {
            label: "Save".into(),
            kind: ButtonKind::Primary,
            icon: "",
            only_icon: false,
            stays: false,
            on: true,
            busy: false,
            disabled: false,
            tooltip: String::new(),
            own: Own::default(),
        }
    }
}

impl Demo for ButtonDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let mut button = Button::new(self.label.clone());
        let mut code = Chain::new(format!("Button::new({:?})", self.label));
        with!(button, code;
            self.kind == ButtonKind::Primary => primary();
            self.kind == ButtonKind::Quiet => quiet();
            self.kind == ButtonKind::Danger => danger();
            !self.icon.is_empty() => icon(self.icon);
            !self.icon.is_empty() && self.only_icon => only_icon();
            self.stays => pressed(self.on => "*on");
            self.busy => busy(true);
            !self.tooltip.is_empty() => tooltip(self.tooltip.clone());
        );
        own!(button, code, self.own);
        if ui.add_enabled(!self.disabled, button).clicked() {
            if self.stays {
                self.on = !self.on;
            } else {
                notify(ui.ctx(), Status::Info, format!("{} was clicked", self.label));
            }
        }

        let inside = if self.stays { "        *on = !*on;\n" } else { "        // What it does.\n" };
        let body = if self.disabled {
            code.statement(4, "let button = ", "", ";") + "    if ui.add_enabled(false, button).clicked() {\n"
        } else {
            code.head(4, "if ", "button", ".show(ui).clicked() {")
        };
        let parameters: &[&str] = if self.stays { &["ui: &mut egui::Ui", "on: &mut bool"] } else { &["ui: &mut egui::Ui"] };
        let body = format!("{body}{inside}    }}\n");
        function("", "draw", parameters, &body)
    }

    fn options(&mut self, ui: &mut Ui) {
        text(ui, "Text", &mut self.label);
        field(ui, "Kind", |ui| Dropdown::new(&mut self.kind, &KINDS, |k| format!("{k:?}")).show(ui));
        let icon = |icon: &&str| if icon.is_empty() { "None".into() } else { icon.to_string() };
        field(ui, "Icon", |ui| Dropdown::new(&mut self.icon, &ICONS, icon).show(ui));
        ui.add_enabled_ui(!self.icon.is_empty(), |ui| Switch::new(&mut self.only_icon, "Only the icon").show(ui));
        Switch::new(&mut self.stays, "Stays pressed").show(ui);
        Switch::new(&mut self.busy, "Busy").show(ui);
        Switch::new(&mut self.disabled, "Disabled").show(ui);
        text(ui, "Tooltip", &mut self.tooltip);
        self.own.options(ui);
    }
}

#[cfg(test)]
impl ButtonDemo {
    pub fn all() -> Vec<Self> {
        let mut all = vec![];
        for kind in KINDS {
            for own in Own::all() {
                for bits in 0..32 {
                    let on = |bit: u32| bits >> bit & 1 == 1;
                    all.push(Self {
                        kind,
                        own: own.clone(),
                        icon: if on(0) { "★" } else { "" },
                        only_icon: on(0),
                        stays: on(1),
                        busy: on(2),
                        disabled: on(3),
                        tooltip: if on(4) { "Say \"hi\" \\ é".into() } else { String::new() },
                        ..Self::default()
                    });
                }
            }
        }
        all
    }
}
