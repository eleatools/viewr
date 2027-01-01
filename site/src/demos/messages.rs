use super::{Demo, Length, Own, field, maybe_status, status, text};
use crate::code::{Chain, function, with};
use viewr::{Banner, Button, Dialog, Dropdown, Notice, Progress, Slider, Spinner, Status, StatusDot, Switch, TextInput, egui::Ui, notify};

pub struct BannerDemo {
    status: Status,
    message: String,
    action: String,
    closes: bool,
    open: bool,
    own: Own,
}

impl Default for BannerDemo {
    fn default() -> Self {
        Self {
            status: Status::Warn,
            message: "You are offline".into(),
            action: "Try again".into(),
            closes: true,
            open: true,
            own: Own::default(),
        }
    }
}

impl Demo for BannerDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let mut banner = Banner::new(self.status, self.message.clone());
        let mut code = Chain::new(format!("Banner::new(Status::{:?}, {:?})", self.status, self.message));
        with!(banner, code;
            !self.action.is_empty() => action(self.action.clone());
            self.closes => open(&mut self.open => "open");
        );
        own!(banner, code, self.own);
        if banner.show(ui) {
            notify(ui.ctx(), Status::Info, format!("{} was clicked", self.action));
        }
        if self.closes && !self.open && Button::new("Show it again").show(ui).clicked() {
            self.open = true;
        }
        let body = if self.action.is_empty() {
            code.drawn(4, "banner", false)
        } else {
            code.head(4, "if ", "banner", ".show(ui) {") + "        // What the button does.\n    }\n"
        };
        let parameters: &[&str] = if self.closes { &["ui: &mut egui::Ui", "open: &mut bool"] } else { &["ui: &mut egui::Ui"] };
        function("", "draw", parameters, &body)
    }

    fn options(&mut self, ui: &mut Ui) {
        status(ui, &mut self.status);
        text(ui, "Text", &mut self.message);
        text(ui, "Button", &mut self.action);
        Switch::new(&mut self.closes, "Can be sent away").show(ui);
        self.own.options(ui);
    }
}

pub struct DialogDemo {
    open: bool,
    name: String,
    title: String,
    status: Option<Status>,
    message: String,
    detail: bool,
    asks: bool,
    accept: String,
    danger: bool,
    other: String,
    cancel: String,
    width: Length,
    own: Own,
}

impl Default for DialogDemo {
    fn default() -> Self {
        Self {
            open: false,
            name: String::new(),
            title: "Delete the project?".into(),
            status: Some(Status::Warn),
            message: "Its files are deleted too.".into(),
            detail: false,
            asks: false,
            accept: "Delete".into(),
            danger: true,
            other: String::new(),
            cancel: "Cancel".into(),
            width: Length { on: false, points: 420.0 },
            own: Own::default(),
        }
    }
}

const DETAIL: &str = "504 Gateway Timeout";

impl Demo for DialogDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        if Button::new("Open the dialog").show(ui).clicked() {
            self.open = true;
        }
        let status = self.status.unwrap_or(Status::Info);
        let mut dialog = Dialog::new(self.title.clone()).id("shown");
        let mut code = Chain::new(format!("Dialog::new({:?})", self.title));
        with!(dialog, code;
            self.status.is_some() => status(status => format!("Status::{status:?}"));
            !self.message.is_empty() => text(self.message.clone());
            self.detail => detail(DETAIL);
            !self.accept.is_empty() => accept(self.accept.clone());
            self.danger => danger();
            self.asks => ready(!self.name.is_empty() => "!name.is_empty()");
            !self.other.is_empty() => other(self.other.clone());
            !self.cancel.is_empty() => cancel(self.cancel.clone());
            self.width.on => width(self.width.points);
        );
        own!(dialog, code, self.own);
        if self.open {
            let answer = if self.asks {
                dialog.show_with(ui, |ui| _ = TextInput::new(&mut self.name).hint("Name").autofocus().show(ui))
            } else {
                dialog.show(ui)
            };
            if let Some(answer) = answer {
                self.open = false;
                notify(ui.ctx(), Status::Info, format!("The answer is {answer:?}"));
            }
        }

        let mut body = String::from("    if Button::new(\"Open\").show(ui).clicked() {\n        *open = true;\n    }\n    if *open {\n");
        body += &code.statement(8, "let dialog = ", "", ";");
        if self.asks {
            body +=
                "        let answer = dialog.show_with(ui, |ui| {\n            TextInput::new(name).hint(\"Name\").autofocus().show(ui);\n";
            body += "        });\n        if let Some(answer) = answer {\n";
        } else {
            body += "        if let Some(answer) = dialog.show(ui) {\n";
        }
        body += "            *open = false;\n            match answer {\n                Answer::Accept => { /* the main button */ }\n";
        body += "                Answer::Other => { /* the second choice */ }\n                Answer::Cancel => {}\n            }\n        }\n    }\n";
        let mut parameters = vec!["ui: &mut egui::Ui", "open: &mut bool"];
        if self.asks {
            parameters.push("name: &mut String");
        }
        function("", "draw", &parameters, &body)
    }

    fn options(&mut self, ui: &mut Ui) {
        text(ui, "Title", &mut self.title);
        let statuses = [None, Some(Status::Info), Some(Status::Ok), Some(Status::Warn), Some(Status::Error)];
        let name = |status: &Option<Status>| status.map_or("None".into(), |s| format!("{s:?}"));
        field(ui, "Status", |ui| Dropdown::new(&mut self.status, &statuses, name).show(ui));
        text(ui, "Text", &mut self.message);
        Switch::new(&mut self.detail, "Box with a long text").show(ui);
        Switch::new(&mut self.asks, "Asks for a name").show(ui);
        text(ui, "Main button", &mut self.accept);
        Switch::new(&mut self.danger, "It destroys something").show(ui);
        text(ui, "Second choice", &mut self.other);
        text(ui, "Cancel button", &mut self.cancel);
        self.width.option(ui, "Its own width", 280.0..=600.0);
        self.own.options(ui);
    }
}

pub struct NoticeDemo {
    status: Status,
    message: String,
    action: String,
}

impl Default for NoticeDemo {
    fn default() -> Self {
        Self { status: Status::Ok, message: "Deleted".into(), action: "Undo".into() }
    }
}

impl Demo for NoticeDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let clicked = Button::new("Delete").show(ui).clicked();
        let (status, message) = (self.status, &self.message);
        let mut body = String::from("    if Button::new(\"Delete\").show(ui).clicked() {\n");
        // The page around this shows all notices.
        let shown = "    // Once in every frame, for all of them:\n    viewr::show_notices(ui);\n";
        if self.action.is_empty() {
            if clicked {
                notify(ui.ctx(), status, message.clone());
            }
            body += &format!("        viewr::notify(ui.ctx(), Status::{status:?}, {message:?});\n    }}\n");
        } else {
            let mut notice = Notice::new(status, message.clone());
            let mut code = Chain::new(format!("Notice::new(Status::{status:?}, {message:?})"));
            with!(notice, code; true => action("undelete", self.action.clone()););
            if clicked {
                notice.send(ui.ctx());
            }
            if Notice::chosen(ui.ctx(), "undelete") {
                notify(ui.ctx(), Status::Info, format!("{} was chosen", self.action));
            }
            body += &code.statement(8, "", ".send(ui.ctx())", ";");
            body += "    }\n    // In every frame, by the name given above:\n    if Notice::chosen(ui.ctx(), \"undelete\") {\n";
            body += "        // What the button does.\n    }\n";
        }
        function("", "draw", &["ui: &mut egui::Ui"], &(body + shown))
    }

    fn options(&mut self, ui: &mut Ui) {
        status(ui, &mut self.status);
        text(ui, "Text", &mut self.message);
        text(ui, "Button", &mut self.action);
        ui.weak("Notices changes where they are, how many there are and how long they stay.");
    }
}

pub struct ProgressDemo {
    done: f32,
    endless: bool,
    ring: bool,
    text: bool,
    width: Length,
    own: Own,
}

impl Default for ProgressDemo {
    fn default() -> Self {
        Self { done: 0.6, endless: false, ring: false, text: true, width: Length { on: false, points: 200.0 }, own: Own::default() }
    }
}

impl Demo for ProgressDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let mut progress = if self.endless { Progress::endless() } else { Progress::new(self.done) };
        let mut code = Chain::new(if self.endless { "Progress::endless()" } else { "Progress::new(done)" });
        let percent = format!("{:.0} %", self.done * 100.0);
        with!(progress, code;
            self.ring => ring();
            self.ring && self.text && !self.endless => text(percent => "format!(\"{:.0} %\", done * 100.0)");
            self.width.on => width(self.width.points);
        );
        own!(progress, code, self.own);
        progress.show(ui);
        let parameters: &[&str] = if self.endless { &["ui: &mut egui::Ui"] } else { &["ui: &mut egui::Ui", "done: f32"] };
        function("", "draw", parameters, &code.drawn(4, "progress", false))
    }

    fn options(&mut self, ui: &mut Ui) {
        ui.add_enabled_ui(!self.endless, |ui| field(ui, "Done", |ui| Slider::new(&mut self.done, 0.0..=1.0).show(ui)));
        Switch::new(&mut self.endless, "Nobody knows how long").show(ui);
        Switch::new(&mut self.ring, "As a ring").show(ui);
        ui.add_enabled_ui(self.ring && !self.endless, |ui| Switch::new(&mut self.text, "Text in the ring").show(ui));
        self.width.option(ui, "Its own width", 40.0..=400.0);
        self.own.options(ui);
    }
}

pub struct SpinnerDemo {
    size: Length,
    tooltip: String,
    own: Own,
}

impl Default for SpinnerDemo {
    fn default() -> Self {
        Self { size: Length { on: false, points: 40.0 }, tooltip: String::new(), own: Own::default() }
    }
}

impl Demo for SpinnerDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let mut spinner = Spinner::new();
        let mut code = Chain::new("Spinner::new()");
        with!(spinner, code;
            self.size.on => size(self.size.points);
            !self.tooltip.is_empty() => tooltip(self.tooltip.clone());
        );
        own!(spinner, code, self.own);
        ui.horizontal(|ui| {
            spinner.show(ui);
            ui.label("Reading the folder");
        });
        let body =
            format!("    ui.horizontal(|ui| {{\n{}        ui.label(\"Reading the folder\");\n    }});\n", code.drawn(8, "spinner", false));
        function("", "draw", &["ui: &mut egui::Ui"], &body)
    }

    fn options(&mut self, ui: &mut Ui) {
        self.size.option(ui, "Its own size", 10.0..=100.0);
        text(ui, "Tooltip", &mut self.tooltip);
        self.own.options(ui);
    }
}

pub struct StatusDotDemo {
    status: Option<Status>,
    text: String,
    glow: bool,
    pulse: bool,
    size: Length,
    tooltip: String,
    own: Own,
}

impl Default for StatusDotDemo {
    fn default() -> Self {
        Self {
            status: Some(Status::Ok),
            text: "Connected".into(),
            glow: true,
            pulse: false,
            size: Length { on: false, points: 20.0 },
            tooltip: String::new(),
            own: Own::default(),
        }
    }
}

impl Demo for StatusDotDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let mut dot = StatusDot::new(self.status);
        let mut code = Chain::new(self.status.map_or("StatusDot::new(None)".into(), |s| format!("StatusDot::new(Status::{s:?})")));
        with!(dot, code;
            !self.text.is_empty() => text(self.text.clone());
            self.glow => glow(true);
            self.pulse => pulse(true);
            self.size.on => size(self.size.points);
            !self.tooltip.is_empty() => tooltip(self.tooltip.clone());
        );
        own!(dot, code, self.own);
        dot.show(ui);
        function("", "draw", &["ui: &mut egui::Ui"], &code.drawn(4, "dot", false))
    }

    fn options(&mut self, ui: &mut Ui) {
        maybe_status(ui, &mut self.status);
        text(ui, "Text", &mut self.text);
        Switch::new(&mut self.glow, "Glows").show(ui);
        Switch::new(&mut self.pulse, "Pulses").show(ui);
        self.size.option(ui, "Its own size", 10.0..=60.0);
        text(ui, "Tooltip", &mut self.tooltip);
        self.own.options(ui);
    }
}

#[cfg(test)]
mod all {
    use super::{super::*, *};

    impl BannerDemo {
        pub fn all() -> Vec<Self> {
            each(3, |on| Self { action: some(on(0), "Try again"), closes: on(1), own: Own::some(on(2)), ..Self::default() })
        }
    }
    impl DialogDemo {
        pub fn all() -> Vec<Self> {
            let make = |on: &dyn Fn(u32) -> bool| Self {
                open: true,
                status: on(0).then_some(Status::Error),
                message: some(on(1), "Text"),
                detail: on(1),
                asks: on(2),
                danger: on(3),
                other: some(on(4), "Archive"),
                cancel: some(on(5), "Cancel"),
                width: Length { on: on(4), points: 420.0 },
                own: Own::some(on(5)),
                ..Self::default()
            };
            each(6, make)
        }
    }
    impl NoticeDemo {
        pub fn all() -> Vec<Self> {
            each(1, |on| Self { action: some(on(0), "Undo"), ..Self::default() })
        }
    }
    impl ProgressDemo {
        pub fn all() -> Vec<Self> {
            let make = |on: &dyn Fn(u32) -> bool| Self {
                endless: on(0),
                ring: on(1),
                text: on(2),
                width: Length { on: on(3), points: 200.0 },
                own: Own::some(on(4)),
                ..Self::default()
            };
            each(5, make)
        }
    }
    impl StatusDotDemo {
        pub fn all() -> Vec<Self> {
            let make = |on: &dyn Fn(u32) -> bool| Self {
                status: on(0).then_some(Status::Warn),
                text: some(on(1), "Connecting…"),
                glow: on(2),
                pulse: on(3),
                size: Length { on: on(4), points: 20.0 },
                tooltip: some(on(5), "Since Monday"),
                own: Own::some(on(6)),
            };
            each(7, make)
        }
    }
    impl SpinnerDemo {
        pub fn all() -> Vec<Self> {
            let make = |on: &dyn Fn(u32) -> bool| Self {
                size: Length { on: on(0), points: 40.0 },
                tooltip: some(on(1), "Still reading"),
                own: Own::some(on(2)),
            };
            each(3, make)
        }
    }
}
