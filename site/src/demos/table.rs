use super::{Demo, Length, Own, field, text};
use crate::code::{Chain, function, with};
use std::collections::BTreeSet;
use viewr::{Button, Column, Dropdown, Sort, Status, Switch, Table, egui::Ui, notify};

#[derive(Clone)]
struct File {
    name: String,
    size: u32,
    shared: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Select {
    None,
    One,
    Several,
}

const COUNTS: [usize; 4] = [0, 6, 50, 100_000];

#[derive(Clone)]
pub struct TableDemo {
    files: Vec<File>,
    count: usize,
    sorts: bool,
    sort: Option<Sort>,
    select: Select,
    one: Option<usize>,
    several: BTreeSet<usize>,
    switches: bool,
    height: Length,
    reveals: bool,
    found: Option<usize>,
    empty: String,
    own: Own,
}

fn files(count: usize) -> Vec<File> {
    const NAMES: [(&str, &str); 6] =
        [("Budget", "ods"), ("Cover", "png"), ("Notes", "txt"), ("Plan", "pdf"), ("Letter", "odt"), ("Logo", "svg")];
    let file = |i: usize| {
        let ((name, kind), round) = (NAMES[i % NAMES.len()], i / NAMES.len());
        let name = if round == 0 { format!("{name}.{kind}") } else { format!("{name} {}.{kind}", round + 1) };
        // Sizes in no order, so that there is something to sort.
        File { name, size: (i as u32 * 7919 + 48) % 5000, shared: i.is_multiple_of(3) }
    };
    (0..count).map(file).collect()
}

impl Default for TableDemo {
    fn default() -> Self {
        Self {
            files: files(6),
            count: 6,
            sorts: true,
            sort: None,
            select: Select::One,
            one: Some(1),
            several: [1, 2].into(),
            switches: true,
            height: Length { on: true, points: 260.0 },
            reveals: false,
            found: None,
            empty: "No files".into(),
            own: Own::default(),
        }
    }
}

impl Demo for TableDemo {
    fn show(&mut self, ui: &mut Ui) -> String {
        let mut columns = vec![Column::new("Name"), Column::new("kB").width(90.0).right()];
        if self.switches {
            columns.push(Column::new("Shared").width(90.0).unsorted());
        }
        let mut table = Table::new(&columns);
        let mut code = Chain::new("Table::new(&columns)");
        with!(table, code;
            self.sorts => sort(&mut self.sort => "sort");
            self.select == Select::One => select(&mut self.one => "selected");
            self.select == Select::Several => select_many(&mut self.several => "selected");
            self.height.on => height(self.height.points);
            self.reveals => reveal(self.found.take() => "found.take()");
            !self.empty.is_empty() => empty(self.empty.clone());
        );
        own!(table, code, self.own);
        let table = table.show(ui, self.files.len(), |row| {
            let file = &mut self.files[row.index()];
            row.text(&file.name);
            row.text(file.size.to_string());
            if self.switches {
                row.cell(|ui| Switch::new(&mut file.shared, "").show(ui));
            }
        });
        if table.sorted
            && let Some(sort) = self.sort
        {
            self.files.sort_by(|a, b| {
                sort.order(match sort.column {
                    0 => a.name.cmp(&b.name),
                    _ => a.size.cmp(&b.size),
                })
            });
            self.one = None;
            self.several.clear();
        }
        if let Some(index) = table.opened {
            notify(ui.ctx(), Status::Info, format!("{} was opened", self.files[index].name));
        }
        self.code(&code)
    }

    fn options(&mut self, ui: &mut Ui) {
        let count = |count: &usize| match count {
            0 => "None".into(),
            100_000 => "100 000".into(),
            count => count.to_string(),
        };
        let before = self.count;
        field(ui, "Rows", |ui| Dropdown::new(&mut self.count, &COUNTS, count).show(ui));
        if self.count != before {
            self.files = files(self.count);
            (self.sort, self.one) = (None, None);
            self.several.clear();
        }
        let selections = [Select::None, Select::One, Select::Several];
        let name = |select: &Select| match select {
            Select::None => "Nothing".into(),
            Select::One => "One row".into(),
            Select::Several => "Several rows".into(),
        };
        field(ui, "Can select", |ui| Dropdown::new(&mut self.select, &selections, name).show(ui));
        Switch::new(&mut self.sorts, "Sorts by its headings").show(ui);
        Switch::new(&mut self.switches, "Column with switches").show(ui);
        self.height.option(ui, "Limited height", 120.0..=500.0);
        Switch::new(&mut self.reveals, "Scrolls to a row").show(ui);
        if self.reveals && Button::new("Show the last row").show(ui).clicked() {
            self.found = self.files.len().checked_sub(1);
        }
        text(ui, "Text without rows", &mut self.empty);
        self.own.options(ui);
    }
}

impl TableDemo {
    /// The function around the table: what its rows hold, and what is done with the response.
    fn code(&self, table: &Chain) -> String {
        let selects = self.select != Select::None;
        let mut items = String::from("struct File {\n    name: String,\n    size: u32,\n");
        items += if self.switches { "    shared: bool,\n}\n" } else { "}\n" };

        let name = "Column::new(\"Name\")";
        let size = "Column::new(\"kB\").width(90.0).right()";
        let mut body = if self.switches {
            let shared = "Column::new(\"Shared\").width(90.0).unsorted()";
            format!("    let columns = [\n        {name},\n        {size},\n        {shared},\n    ];\n")
        } else {
            format!("    let columns = [{name}, {size}];\n")
        };
        body += &table.statement(4, "let table = ", "", ";");
        let answer = if self.sorts || selects { "let response = " } else { "" };
        body += &format!("    {answer}table.show(ui, files.len(), |row| {{\n");
        body += if self.switches { "        let file = &mut files[row.index()];\n" } else { "        let file = &files[row.index()];\n" };
        body += "        row.text(&file.name);\n        row.text(file.size.to_string());\n";
        if self.switches {
            body += "        row.cell(|ui| Switch::new(&mut file.shared, \"\").show(ui));\n";
        }
        body += "    });\n";
        if self.sorts {
            body += "    if response.sorted\n        && let Some(sort) = *sort\n    {\n        files.sort_by(|a, b| {\n";
            body += "            sort.order(match sort.column {\n                0 => a.name.cmp(&b.name),\n";
            body += "                _ => a.size.cmp(&b.size),\n            })\n        });\n";
            body += match self.select {
                Select::None => "",
                Select::One => "        // It is a place, which another file has now.\n        *selected = None;\n",
                Select::Several => "        // They are places, which other files have now.\n        selected.clear();\n",
            };
            body += "    }\n";
        }
        if selects {
            body += "    if let Some(index) = response.opened {\n        // Double-clicked, or Enter was pressed.\n";
            body += "        println!(\"{}\", files[index].name);\n    }\n";
        }

        let files = if self.sorts || self.switches { "files: &mut [File]" } else { "files: &[File]" };
        let mut parameters = vec!["ui: &mut egui::Ui", files];
        if self.sorts {
            parameters.push("sort: &mut Option<Sort>");
        }
        match self.select {
            Select::None => {}
            Select::One => parameters.push("selected: &mut Option<usize>"),
            Select::Several => parameters.push("selected: &mut BTreeSet<usize>"),
        }
        if self.reveals {
            parameters.push("found: &mut Option<usize>");
        }
        let code = function(&items, "draw", &parameters, &body);
        if self.select == Select::Several { format!("use std::collections::BTreeSet;\n{code}") } else { code }
    }

    #[cfg(test)]
    pub fn all() -> Vec<Self> {
        let mut all = vec![];
        for select in [Select::None, Select::One, Select::Several] {
            for own in Own::all() {
                for bits in 0..32 {
                    let on = |bit: u32| bits >> bit & 1 == 1;
                    all.push(Self {
                        select,
                        own: own.clone(),
                        sorts: on(0),
                        switches: on(1),
                        height: Length { on: on(2), points: 260.0 },
                        reveals: on(4),
                        empty: if on(3) { "No files".into() } else { String::new() },
                        ..Self::default()
                    });
                }
            }
        }
        all
    }
}
