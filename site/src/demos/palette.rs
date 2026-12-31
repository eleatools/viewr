use super::{Demo, Length, text};
use crate::code::{Chain, function, with};
use viewr::{
    Action, Actions, Button, Menu, Status, Switch,
    egui::{Key, Modifiers, Ui},
    notify,
};

#[derive(Clone, PartialEq)]
enum Do {
    Save,
    SaveAs,
    Sidebar,
    Delete,
}

pub struct ActionsDemo {
    sidebar: bool,
    changed: bool,
    palette: bool,
    menu: bool,
    button: bool,
    hint: String,
    nothing: String,
    width: Length,
}

impl Default for ActionsDemo {
    fn default() -> Self {
        Self {
            sidebar: true,
            changed: true,
            palette: true,
            menu: true,
            button: true,
            hint: String::new(),
            nothing: String::new(),
            width: Length { on: false, points: 400.0 },
        }
    }
}

const DO: &str = "#[derive(Clone, PartialEq)]\nenum Do {\n    Save,\n    SaveAs,\n    Sidebar,\n    Delete,\n}\n";

const DECLARED: &str = "    // Before the rest of the window, so that the keys come here first.
    let all = [
        Action::new(Do::Save, \"Save\")
            .group(\"File\")
            .keys(Modifiers::COMMAND, Key::S)
            .enabled(changed),
        Action::new(Do::SaveAs, \"Save as…\")
            .group(\"File\")
            .keys(Modifiers::COMMAND | Modifiers::SHIFT, Key::S),
        Action::new(Do::Sidebar, \"Show sidebar\")
            .group(\"View\")
            .keys(Modifiers::COMMAND, Key::B)
            .checked(*sidebar),
        Action::new(Do::Delete, \"Delete project\")
            .group(\"File\")
            .danger(),
    ];
";

const DONE: &str = "    // After it: the one place that does the work.
    match actions.show(ui) {
        Some(Do::Save) => { /* … */ }
        Some(Do::SaveAs) => { /* … */ }
        Some(Do::Sidebar) => *sidebar = !*sidebar,
        Some(Do::Delete) => { /* … */ }
        None => {}
    }
";

impl Demo for ActionsDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let all = [
            Action::new(Do::Save, "Save").group("File").keys(Modifiers::COMMAND, Key::S).enabled(self.changed),
            Action::new(Do::SaveAs, "Save as…").group("File").keys(Modifiers::COMMAND | Modifiers::SHIFT, Key::S),
            Action::new(Do::Sidebar, "Show sidebar").group("View").keys(Modifiers::COMMAND, Key::B).checked(self.sidebar),
            Action::new(Do::Delete, "Delete project").group("File").danger(),
        ];
        let mut actions = Actions::new(ui, all);
        let mut code = Chain::new("Actions::new(ui, all)");
        with!(actions, code;
            self.palette => palette(Modifiers::COMMAND => "Modifiers::COMMAND", Key::K => "Key::K");
            !self.hint.is_empty() => hint(self.hint.clone());
            !self.nothing.is_empty() => nothing(self.nothing.clone());
            self.width.on => width(self.width.points);
        );
        let mut body = DECLARED.to_string();
        body += &code.statement(4, if self.menu { "let mut actions = " } else { "let actions = " }, "", ";");
        if self.menu || self.button {
            body += "\n";
        }
        ui.horizontal_wrapped(|ui| {
            if self.menu {
                Menu::new("File").show(ui, |ui| {
                    actions.item(ui, Do::Save);
                    actions.item(ui, Do::SaveAs);
                    ui.separator();
                    actions.item(ui, Do::Delete);
                });
            }
            if self.button && Button::new("All actions").show(ui).clicked() {
                actions.open(ui);
            }
        });
        if self.menu {
            body += "    Menu::new(\"File\").show(ui, |ui| {\n        actions.item(ui, Do::Save);\n        actions.item(ui, Do::SaveAs);\n        \
                     ui.separator();\n        actions.item(ui, Do::Delete);\n    });\n";
        }
        if self.button {
            body += "    if Button::new(\"All actions\").show(ui).clicked() {\n        actions.open(ui);\n    }\n";
        }
        body += "\n";
        body += DONE;
        let name = match actions.show(ui) {
            Some(Do::Save) => "Save",
            Some(Do::SaveAs) => "Save as…",
            Some(Do::Sidebar) => {
                self.sidebar = !self.sidebar;
                "Show sidebar"
            }
            Some(Do::Delete) => "Delete project",
            None => "",
        };
        if !name.is_empty() {
            notify(ui.ctx(), Status::Info, format!("{name} was chosen"));
        }
        function(DO, "draw", &["ui: &mut egui::Ui", "changed: bool", "sidebar: &mut bool"], &body).replacen(
            "use viewr::",
            "use viewr::egui::{Key, Modifiers};\nuse viewr::",
            1,
        )
    }

    fn options(&mut self, ui: &mut Ui) {
        let keys = |modifiers, key| ui.ctx().format_shortcut(&viewr::egui::KeyboardShortcut::new(modifiers, key));
        let (palette, sidebar) = (keys(Modifiers::COMMAND, Key::K), keys(Modifiers::COMMAND, Key::B));
        ui.weak(format!("Click the page once, then try {palette} or {sidebar}."));
        Switch::new(&mut self.palette, format!("The palette opens with {palette}")).show(ui);
        Switch::new(&mut self.button, "A button that opens it").show(ui);
        Switch::new(&mut self.menu, "A menu").show(ui);
        Switch::new(&mut self.changed, "There is something to save").show(ui);
        text(ui, "Hint of the palette", &mut self.hint);
        text(ui, "When nothing is found", &mut self.nothing);
        self.width.option(ui, "Its own width", 240.0..=700.0);
    }
}

#[cfg(test)]
mod all {
    use super::{super::*, *};

    impl ActionsDemo {
        pub fn all() -> Vec<Self> {
            let make = |on: &dyn Fn(u32) -> bool| Self {
                palette: on(0),
                menu: on(1),
                button: on(2),
                hint: some(on(3), "Find an action"),
                nothing: some(on(3), "No such action"),
                width: Length { on: on(4), points: 400.0 },
                ..Self::default()
            };
            each(5, make)
        }
    }
}
