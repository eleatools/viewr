use super::{Demo, Own, field, no_options, text};
use crate::code::{Chain, function, with};
use viewr::{
    Button, ButtonKind, CopyButton, Dropdown, Icon, Menu, MenuBar, MenuItem, Status, Switch, TextInput,
    egui::{self, Color32, Painter, Rect, Sense, Ui},
    notify, popover, tooltip,
};

pub struct CopyButtonDemo {
    copied: String,
    label: String,
    kind: ButtonKind,
    disabled: bool,
    own: Own,
}

impl Default for CopyButtonDemo {
    fn default() -> Self {
        let copied = "cargo add viewr".into();
        Self { copied, label: "Copy command".into(), kind: ButtonKind::Secondary, disabled: false, own: Own::default() }
    }
}

impl Demo for CopyButtonDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let mut button = CopyButton::new(self.copied.clone());
        let mut code = Chain::new(format!("CopyButton::new({:?})", self.copied));
        with!(button, code;
            !self.label.is_empty() => label(self.label.clone());
            self.kind != ButtonKind::Secondary => kind(self.kind => format!("ButtonKind::{:?}", self.kind));
        );
        own!(button, code, self.own);
        ui.add_enabled(!self.disabled, button);
        function("", "draw", &["ui: &mut egui::Ui"], &code.drawn(4, "button", self.disabled))
    }

    fn options(&mut self, ui: &mut Ui) {
        text(ui, "What it copies", &mut self.copied);
        text(ui, "Text beside the icon", &mut self.label);
        let kinds = [ButtonKind::Primary, ButtonKind::Secondary, ButtonKind::Quiet];
        field(ui, "Kind", |ui| Dropdown::new(&mut self.kind, &kinds, |k| format!("{k:?}")).show(ui));
        Switch::new(&mut self.disabled, "Disabled").show(ui);
        self.own.options(ui);
    }
}

#[derive(Default)]
pub struct IconDemo {
    drawn: bool,
    only_icon: bool,
}

fn record(painter: &Painter, rect: Rect, color: Color32) {
    painter.circle_filled(rect.center(), rect.width() / 3.0, color);
}

impl Demo for IconDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let icon = || if self.drawn { Icon::paint(record) } else { "★".into() };
        let (label, written) = if self.drawn { ("Record", "Icon::paint(record)") } else { ("Favourite", "\"★\"") };
        let mut button = Button::new(label);
        let mut code = Chain::new(format!("Button::new({label:?})"));
        with!(button, code;
            true => icon(icon() => written);
            self.only_icon => only_icon();
        );
        button.show(ui);
        let items = "/// In the colour of the text beside it.\nfn record(painter: &egui::Painter, rect: egui::Rect, color: egui::Color32) {\n    \
                     painter.circle_filled(rect.center(), rect.width() / 3.0, color);\n}\n";
        function(if self.drawn { items } else { "" }, "draw", &["ui: &mut egui::Ui"], &code.drawn(4, "button", false))
            .replace("egui::egui::", "egui::")
    }

    fn options(&mut self, ui: &mut Ui) {
        field(ui, "What it is", |ui| {
            Dropdown::new(&mut self.drawn, &[false, true], |drawn| if *drawn { "Drawn" } else { "A character" }.into()).show(ui)
        });
        Switch::new(&mut self.only_icon, "Without the text").show(ui);
        ui.weak("An image goes in the same place, with egui's include_image!. A List and an EmptyState take icons too.");
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Place {
    Button,
    Bar,
    Pointer,
}

pub struct MenuDemo {
    place: Place,
    wrap: bool,
    shortcuts: bool,
    tick: bool,
    inner: bool,
    danger: bool,
    own: Own,
}

impl Default for MenuDemo {
    fn default() -> Self {
        Self { place: Place::Button, wrap: true, shortcuts: true, tick: true, inner: true, danger: true, own: Own::default() }
    }
}

fn chosen(ui: &Ui, name: &str) {
    notify(ui.ctx(), Status::Info, format!("{name} was chosen"));
}

impl MenuDemo {
    fn items(&mut self, ui: &mut Ui) {
        let mut open = MenuItem::new("Open…");
        if self.shortcuts {
            open = open.shortcut("Ctrl+O");
        }
        if open.show(ui).clicked() {
            chosen(ui, "Open…");
        }
        if self.inner {
            Menu::new("Open recent").show(ui, |ui| {
                if MenuItem::new("notes.txt").show(ui).clicked() {
                    chosen(ui, "notes.txt");
                }
            });
        }
        if self.tick && MenuItem::new("Wrap text").checked(self.wrap).show(ui).clicked() {
            self.wrap = !self.wrap;
        }
        if self.danger {
            ui.separator();
            if MenuItem::new("Delete").danger().show(ui).clicked() {
                chosen(ui, "Delete");
            }
        }
    }

    fn items_code(&self, indent: usize) -> String {
        let shortcut = if self.shortcuts { ".shortcut(\"Ctrl+O\")" } else { "" };
        let mut code = format!("if MenuItem::new(\"Open…\"){shortcut}.show(ui).clicked() {{\n    // What it does.\n}}\n");
        if self.inner {
            code += "Menu::new(\"Open recent\").show(ui, |ui| {\n    if MenuItem::new(\"notes.txt\").show(ui).clicked() {\n";
            code += "        // What it does.\n    }\n});\n";
        }
        if self.tick {
            code += "if MenuItem::new(\"Wrap text\").checked(*wrap).show(ui).clicked() {\n    *wrap = !*wrap;\n}\n";
        }
        if self.danger {
            code += "ui.separator();\nif MenuItem::new(\"Delete\").danger().show(ui).clicked() {\n    // What it does.\n}\n";
        }
        code.lines().map(|line| format!("{}{line}\n", " ".repeat(indent))).collect()
    }
}

impl Demo for MenuDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let own = self.own.clone();
        let body = match self.place {
            Place::Button => {
                let mut menu = Menu::new("File");
                let mut code = Chain::new("Menu::new(\"File\")");
                own!(menu, code, own);
                menu.show(ui, |ui| self.items(ui));
                format!("{}{}    }});\n", code.head(4, "", "menu", ".show(ui, |ui| {"), self.items_code(8))
            }
            Place::Bar => {
                let mut bar = MenuBar::new();
                let mut code = Chain::new("MenuBar::new()");
                own!(bar, code, own);
                bar.show(ui, |ui| {
                    Menu::new("File").show(ui, |ui| self.items(ui));
                    Menu::new("Help").show(ui, |ui| {
                        if MenuItem::new("About").show(ui).clicked() {
                            chosen(ui, "About");
                        }
                    });
                });
                let mut body = String::from("    // `docked` puts it along the top of the window instead.\n");
                body += &code.head(4, "", "bar", ".show(ui, |ui| {");
                body += &format!("        Menu::new(\"File\").show(ui, |ui| {{\n{}        }});\n", self.items_code(12));
                body += "        Menu::new(\"Help\").show(ui, |ui| {\n            if MenuItem::new(\"About\").show(ui).clicked() {\n";
                body + "                // What it does.\n            }\n        });\n    });\n"
            }
            Place::Pointer => {
                let label = ui.add(egui::Label::new("Click here with the secondary button").sense(Sense::click()));
                Menu::context(ui, &label, |ui| self.items(ui));
                let mut body = String::from("    // What it opens on has to take clicks.\n    let label = egui::Label::new(\"Notes\");\n");
                body += "    let label = ui.add(label.sense(egui::Sense::click()));\n    Menu::context(ui, &label, |ui| {\n";
                body + &self.items_code(8) + "    });\n"
            }
        };
        let parameters: &[&str] = if self.tick { &["ui: &mut egui::Ui", "wrap: &mut bool"] } else { &["ui: &mut egui::Ui"] };
        function("", "draw", parameters, &body)
    }

    fn options(&mut self, ui: &mut Ui) {
        let name = |place: &Place| match place {
            Place::Button => "Behind a button".into(),
            Place::Bar => "In a menu bar".into(),
            Place::Pointer => "On the secondary button".into(),
        };
        field(ui, "Place", |ui| Dropdown::new(&mut self.place, &[Place::Button, Place::Bar, Place::Pointer], name).show(ui));
        Switch::new(&mut self.shortcuts, "Names the keys").show(ui);
        Switch::new(&mut self.inner, "A menu inside").show(ui);
        Switch::new(&mut self.tick, "Something on or off").show(ui);
        Switch::new(&mut self.danger, "Something that destroys").show(ui);
        if self.place != Place::Pointer {
            self.own.options(ui);
        }
    }
}

#[derive(Default)]
pub struct PopoverDemo {
    wrap: bool,
    find: String,
}

impl Demo for PopoverDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let button = Button::new("View").show(ui);
        popover(ui, &button, |ui| {
            TextInput::new(&mut self.find).hint("Find").show(ui);
            Switch::new(&mut self.wrap, "Wrap text").show(ui);
        });
        let body = "    let button = Button::new(\"View\").show(ui);\n    viewr::popover(ui, &button, |ui| {\n        \
                    TextInput::new(find).hint(\"Find\").show(ui);\n        Switch::new(wrap, \"Wrap text\").show(ui);\n    });\n";
        function("", "draw", &["ui: &mut egui::Ui", "find: &mut String", "wrap: &mut bool"], body)
    }

    fn options(&mut self, ui: &mut Ui) {
        no_options(ui);
    }
}

pub struct TooltipDemo {
    text: String,
    other: bool,
}

impl Default for TooltipDemo {
    fn default() -> Self {
        Self { text: "Resets every month".into(), other: false }
    }
}

impl Demo for TooltipDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let body = if self.other {
            let label = ui.label("Quota");
            tooltip(ui, &label, self.text.clone());
            format!("    let label = ui.label(\"Quota\");\n    viewr::tooltip(ui, &label, {:?});\n", self.text)
        } else {
            Button::new("Quota").tooltip(self.text.clone()).show(ui);
            let mut code = Chain::new("Button::new(\"Quota\")");
            code.call("tooltip", &[format!("{:?}", self.text)]);
            code.drawn(4, "button", false)
        };
        function("", "draw", &["ui: &mut egui::Ui"], &body)
    }

    fn options(&mut self, ui: &mut Ui) {
        text(ui, "Text", &mut self.text);
        let name = |other: &bool| if *other { "Something of egui".into() } else { "A component of viewr".into() };
        field(ui, "On", |ui| Dropdown::new(&mut self.other, &[false, true], name).show(ui));
    }
}

#[cfg(test)]
mod all {
    use super::{super::*, *};

    impl CopyButtonDemo {
        pub fn all() -> Vec<Self> {
            let make = |on: &dyn Fn(u32) -> bool| Self {
                label: some(on(0), "Copy"),
                kind: if on(1) { ButtonKind::Quiet } else { ButtonKind::Secondary },
                disabled: on(2),
                own: Own::some(on(3)),
                ..Self::default()
            };
            each(4, make)
        }
    }
    impl IconDemo {
        pub fn all() -> Vec<Self> {
            each(2, |on| Self { drawn: on(0), only_icon: on(1) })
        }
    }
    impl MenuDemo {
        pub fn all() -> Vec<Self> {
            let make = |place| {
                each(5, move |on| Self {
                    place,
                    wrap: true,
                    shortcuts: on(0),
                    tick: on(1),
                    inner: on(2),
                    danger: on(3),
                    own: Own::some(on(4)),
                })
            };
            [Place::Button, Place::Bar, Place::Pointer].into_iter().flat_map(make).collect()
        }
    }
    impl PopoverDemo {
        pub fn all() -> Vec<Self> {
            vec![Self::default()]
        }
    }
    impl TooltipDemo {
        pub fn all() -> Vec<Self> {
            each(1, |on| Self { other: on(0), ..Self::default() })
        }
    }
}
