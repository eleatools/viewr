use super::{Demo, Length, Own, field, maybe_status, text};
use crate::code::{Chain, function, with};
use viewr::{Badge, Button, Card, Dropdown, EmptyState, Highlight, List, Status, Switch, Tabs, egui::Ui, notify};

pub struct BadgeDemo {
    label: String,
    status: Option<Status>,
    tooltip: String,
    own: Own,
}

impl Default for BadgeDemo {
    fn default() -> Self {
        Self { label: "Paid".into(), status: Some(Status::Ok), tooltip: String::new(), own: Own::default() }
    }
}

impl Demo for BadgeDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let mut badge = Badge::new(self.label.clone());
        let mut code = Chain::new(format!("Badge::new({:?})", self.label));
        let status = self.status.unwrap_or(Status::Info);
        with!(badge, code;
            self.status.is_some() => status(status => format!("Status::{status:?}"));
            !self.tooltip.is_empty() => tooltip(self.tooltip.clone());
        );
        own!(badge, code, self.own);
        badge.show(ui);
        function("", "draw", &["ui: &mut egui::Ui"], &code.drawn(4, "badge", false))
    }

    fn options(&mut self, ui: &mut Ui) {
        text(ui, "Text", &mut self.label);
        maybe_status(ui, &mut self.status);
        text(ui, "Tooltip", &mut self.tooltip);
        self.own.options(ui);
    }
}

pub struct HighlightDemo {
    text: String,
    find: String,
    ignore_case: bool,
    truncate: bool,
    tooltip: String,
    own: Own,
}

impl Default for HighlightDemo {
    fn default() -> Self {
        let text = "The harbour opens at six. Boats that stay overnight pay at the office beside the harbour gate.";
        Self { text: text.into(), find: "harbour".into(), ignore_case: true, truncate: false, tooltip: String::new(), own: Own::default() }
    }
}

impl Demo for HighlightDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let (mut within, mut find) = (self.text.clone(), self.find.clone());
        let mut body = String::new();
        if self.ignore_case {
            (within, find) = (within.to_ascii_lowercase(), find.to_ascii_lowercase());
            body += "    // Everything keeps its place in this, which it may not in `to_lowercase`.\n";
            body += "    let (within, find) = (text.to_ascii_lowercase(), find.to_ascii_lowercase());\n";
        }
        let (searched, wanted) = if self.ignore_case { ("within", "&find") } else { ("text", "find") };
        body += &format!("    let found = {searched}.match_indices({wanted}).map(|(at, part)| at..at + part.len());\n");
        let found = within.match_indices(&find).map(|(at, part)| at..at + part.len());
        let mut highlight = Highlight::new(self.text.clone(), found);
        let mut code = Chain::new("Highlight::new(text, found)");
        with!(highlight, code;
            self.truncate => truncate();
            !self.tooltip.is_empty() => tooltip(self.tooltip.clone());
        );
        own!(highlight, code, self.own);
        highlight.show(ui);
        body += &code.drawn(4, "highlight", false);
        function("", "draw", &["ui: &mut egui::Ui", "text: &str", "find: &str"], &body)
    }

    fn options(&mut self, ui: &mut Ui) {
        text(ui, "Text", &mut self.text);
        text(ui, "Find", &mut self.find);
        Switch::new(&mut self.ignore_case, "Ignore case").show(ui);
        Switch::new(&mut self.truncate, "On one line").show(ui);
        text(ui, "Tooltip", &mut self.tooltip);
        self.own.options(ui);
    }
}

pub struct CardDemo {
    title: String,
    own: Own,
}

impl Default for CardDemo {
    fn default() -> Self {
        Self { title: "Account".into(), own: Own::default() }
    }
}

impl Demo for CardDemo {
    fn on_page(&self) -> bool {
        true
    }

    fn show(&mut self, ui: &mut Ui) -> String {
        let mut card = Card::new(self.title.clone());
        let mut code = Chain::new(format!("Card::new({:?})", self.title));
        own!(card, code, self.own);
        card.show(ui, |ui| {
            ui.label("Ada Lovelace");
            Button::new("Sign out").show(ui);
        });
        let mut body = code.head(4, "", "card", ".show(ui, |ui| {");
        body += "        ui.label(\"Ada Lovelace\");\n        Button::new(\"Sign out\").show(ui);\n    });\n";
        function("", "draw", &["ui: &mut egui::Ui"], &body)
    }

    fn options(&mut self, ui: &mut Ui) {
        text(ui, "Title", &mut self.title);
        self.own.options(ui);
    }
}

pub struct EmptyStateDemo {
    title: String,
    text: String,
    icon: bool,
    action: String,
    own: Own,
}

impl Default for EmptyStateDemo {
    fn default() -> Self {
        Self {
            title: "No projects yet".into(),
            text: "They appear here once you make one".into(),
            icon: true,
            action: "New project".into(),
            own: Own::default(),
        }
    }
}

impl Demo for EmptyStateDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let mut empty = EmptyState::new(self.title.clone());
        let mut code = Chain::new(format!("EmptyState::new({:?})", self.title));
        with!(empty, code;
            !self.text.is_empty() => text(self.text.clone());
            self.icon => icon("★");
            !self.action.is_empty() => action(self.action.clone());
        );
        own!(empty, code, self.own);
        if empty.show(ui) {
            notify(ui.ctx(), Status::Info, format!("{} was clicked", self.action));
        }
        let body = if self.action.is_empty() {
            code.drawn(4, "empty", false)
        } else {
            code.head(4, "if ", "empty", ".show(ui) {") + "        // What the button does.\n    }\n"
        };
        function("", "draw", &["ui: &mut egui::Ui"], &body)
    }

    fn options(&mut self, ui: &mut Ui) {
        text(ui, "Title", &mut self.title);
        text(ui, "Text", &mut self.text);
        Switch::new(&mut self.icon, "Icon").show(ui);
        text(ui, "Button", &mut self.action);
        self.own.options(ui);
    }
}

const FOLDERS: [&str; 4] = ["Inbox", "Drafts", "Sent", "Archive"];

pub struct ListDemo {
    folder: &'static str,
    /// Those picked when there can be more than one.
    several: Vec<&'static str>,
    many: bool,
    icon: bool,
    badge: bool,
    /// Marked in the texts.
    find: String,
    /// In the order the user puts them in.
    folders: Vec<&'static str>,
    reorder: bool,
    disabled: bool,
    width: Length,
    own: Own,
}

impl Default for ListDemo {
    fn default() -> Self {
        let width = Length { on: true, points: 220.0 };
        let folders = FOLDERS.to_vec();
        Self {
            folder: "Inbox",
            several: vec!["Inbox"],
            many: false,
            icon: true,
            badge: true,
            find: String::new(),
            folders,
            reorder: true,
            disabled: false,
            width,
            own: Own::default(),
        }
    }
}

impl Demo for ListDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let mut moved = None;
        let (mut list, start) = if self.many {
            (List::many(&mut self.several, &self.folders, |f| f.to_string()), "many(chosen")
        } else {
            (List::new(&mut self.folder, &self.folders, |f| f.to_string()), "new(folder")
        };
        let mut code = Chain::new(format!("List::{start}, {}folders, |f| f.to_string())", if self.reorder { "" } else { "&" }));
        with!(list, code;
            self.icon => icon(|_| "★" => "|_| \"★\"");
            self.badge => badge(|f| (*f == "Inbox").then(|| Badge::new("3")) => "|f| (*f == \"Inbox\").then(|| Badge::new(\"3\"))");
            !self.find.is_empty() => highlight(
                |f| f.match_indices(&self.find).map(|(at, part)| at..at + part.len()).collect()
                    => format!("|f| f.match_indices({:?}).map(|(at, part)| at..at + part.len()).collect()", self.find)
            );
            self.width.on => width(self.width.points);
            self.reorder => reorder(&mut moved => "&mut moved");
        );
        own!(list, code, self.own);
        ui.add_enabled(!self.disabled, list);
        if let Some(moved) = moved {
            moved.apply(&mut self.folders);
        }
        let body = code.drawn(4, "list", self.disabled);
        if self.reorder {
            let body =
                format!("    let mut moved = None;\n{body}    if let Some(moved) = moved {{\n        moved.apply(folders);\n    }}\n");
            let value = if self.many { "chosen: &mut Vec<String>" } else { "folder: &mut String" };
            return function("", "draw", &["ui: &mut egui::Ui", value, "folders: &mut Vec<String>"], &body);
        }
        let body = format!("    let folders = {FOLDERS:?};\n{body}");
        let value = if self.many { "chosen: &mut Vec<&'static str>" } else { "folder: &mut &'static str" };
        function("", "draw", &["ui: &mut egui::Ui", value], &body)
    }

    fn options(&mut self, ui: &mut Ui) {
        Switch::new(&mut self.many, "Several can be picked").show(ui);
        Switch::new(&mut self.icon, "Icons").show(ui);
        Switch::new(&mut self.badge, "Badge on the Inbox").show(ui);
        text(ui, "Marked in the texts", &mut self.find);
        Switch::new(&mut self.reorder, "Rows can be dragged").show(ui);
        Switch::new(&mut self.disabled, "Disabled").show(ui);
        self.width.option(ui, "Its own width", 120.0..=400.0);
        self.own.options(ui);
    }
}

pub struct TabsDemo {
    page: &'static str,
    /// Files that the user has open, in place of pages.
    files: bool,
    file: String,
    open: Vec<String>,
    /// How many were opened, for a new name.
    opened: usize,
    mark: bool,
    close: bool,
    reorder: bool,
    scroll: bool,
    disabled: bool,
    own: Own,
}

impl Default for TabsDemo {
    fn default() -> Self {
        let open: Vec<String> = ["notes.txt", "plan.md", "budget.csv"].map(String::from).into();
        Self {
            page: "General",
            files: false,
            file: open[0].clone(),
            opened: open.len(),
            open,
            mark: true,
            close: true,
            reorder: true,
            scroll: true,
            disabled: false,
            own: Own::default(),
        }
    }
}

impl TabsDemo {
    fn pages(&mut self, ui: &mut Ui) -> String {
        let mut tabs = Tabs::new(&mut self.page, &["General", "Account", "Billing"], |p| p.to_string());
        let mut code = Chain::new("Tabs::new(page, &pages, |p| p.to_string())");
        own!(tabs, code, self.own);
        ui.add_enabled(!self.disabled, tabs);
        ui.label(match self.page {
            "General" => "What holds for the whole app",
            "Account" => "Who you are",
            _ => "What you pay",
        });
        let mut body = String::from("    let pages = [\"General\", \"Account\", \"Billing\"];\n");
        body += &code.drawn(4, "tabs", self.disabled);
        body += "    ui.label(match *page {\n        \"General\" => \"What holds for the whole app\",\n";
        body += "        \"Account\" => \"Who you are\",\n        _ => \"What you pay\",\n    });\n";
        function("", "draw", &["ui: &mut egui::Ui", "page: &mut &'static str"], &body)
    }

    fn open_files(&mut self, ui: &mut Ui) -> String {
        let (mut closed, mut moved) = (None, None);
        let mut tabs = Tabs::new(&mut self.file, &self.open, |f| f.clone());
        let mut code = Chain::new("Tabs::new(file, files, |f| f.clone())");
        with!(tabs, code;
            self.mark => mark(|f| f.ends_with(".md") => "|f| f.ends_with(\".md\")");
            self.close => close(&mut closed => "&mut closed");
            self.reorder => reorder(&mut moved => "&mut moved");
            self.scroll => scroll();
        );
        own!(tabs, code, self.own);
        ui.add_enabled(!self.disabled, tabs);
        if let Some(moved) = moved {
            moved.apply(&mut self.open);
        }
        if let Some(closed) = closed {
            let gone = self.open.remove(closed);
            if gone == self.file
                && let Some(next) = self.open.get(closed).or(self.open.last())
            {
                self.file = next.clone();
            }
        }
        let mut body = String::new();
        if self.close {
            body += "    let mut closed = None;\n";
        }
        if self.reorder {
            body += "    let mut moved = None;\n";
        }
        body += &code.drawn(4, "tabs", self.disabled);
        if self.reorder {
            body += "    if let Some(moved) = moved {\n        moved.apply(files);\n    }\n";
        }
        if self.close {
            body += "    if let Some(closed) = closed {\n        let gone = files.remove(closed);\n        \
                     // The one that takes its place, or the last.\n        if gone == *file\n            \
                     && let Some(next) = files.get(closed).or(files.last())\n        {\n            \
                     *file = next.clone();\n        }\n    }\n";
        }
        let files = if self.close || self.reorder { "files: &mut Vec<String>" } else { "files: &[String]" };
        function("", "draw", &["ui: &mut egui::Ui", "file: &mut String", files], &body)
    }
}

impl Demo for TabsDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        if self.files { self.open_files(ui) } else { self.pages(ui) }
    }

    fn options(&mut self, ui: &mut Ui) {
        let name = |files: &bool| if *files { "Open files" } else { "Pages" }.into();
        field(ui, "What they are", |ui| Dropdown::new(&mut self.files, &[false, true], name).show(ui));
        if self.files {
            if Button::new("Open another file").show(ui).clicked() {
                self.opened += 1;
                self.file = format!("file {}.txt", self.opened);
                self.open.push(self.file.clone());
            }
            Switch::new(&mut self.close, "They can be closed").show(ui);
            Switch::new(&mut self.mark, "A mark on some").show(ui);
            Switch::new(&mut self.reorder, "They can be dragged").show(ui);
            Switch::new(&mut self.scroll, "They scroll on one line").show(ui);
        }
        Switch::new(&mut self.disabled, "Disabled").show(ui);
        self.own.options(ui);
    }
}

#[cfg(test)]
mod all {
    use super::{super::*, *};

    impl BadgeDemo {
        pub fn all() -> Vec<Self> {
            let make = |on: &dyn Fn(u32) -> bool| Self {
                status: on(0).then_some(Status::Warn),
                tooltip: some(on(1), "Since Monday"),
                own: Own::some(on(2)),
                ..Self::default()
            };
            each(3, make)
        }
    }
    impl HighlightDemo {
        pub fn all() -> Vec<Self> {
            let make = |on: &dyn Fn(u32) -> bool| Self {
                ignore_case: on(0),
                truncate: on(1),
                tooltip: some(on(2), "Found twice"),
                own: Own::some(on(3)),
                ..Self::default()
            };
            each(4, make)
        }
    }
    impl CardDemo {
        pub fn all() -> Vec<Self> {
            each(1, |on| Self { own: Own::some(on(0)), ..Self::default() })
        }
    }
    impl EmptyStateDemo {
        pub fn all() -> Vec<Self> {
            let make = |on: &dyn Fn(u32) -> bool| Self {
                text: some(on(0), "Make one"),
                icon: on(1),
                action: some(on(2), "New"),
                own: Own::some(on(3)),
                ..Self::default()
            };
            each(4, make)
        }
    }
    impl ListDemo {
        pub fn all() -> Vec<Self> {
            let make = |on: &dyn Fn(u32) -> bool| Self {
                icon: on(0),
                badge: on(1),
                disabled: on(2),
                width: Length { on: on(3), points: 220.0 },
                own: Own::some(on(4)),
                reorder: on(5),
                find: some(on(6), "in"),
                many: on(7),
                ..Self::default()
            };
            each(8, make)
        }
    }
    impl TabsDemo {
        pub fn all() -> Vec<Self> {
            let make = |on: &dyn Fn(u32) -> bool| Self {
                disabled: on(0),
                own: Own::some(on(1)),
                files: on(2),
                mark: on(3),
                close: on(4),
                reorder: on(5),
                scroll: on(6),
                ..Self::default()
            };
            each(7, make)
        }
    }
}
