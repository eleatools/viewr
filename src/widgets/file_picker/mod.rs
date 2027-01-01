//! Choosing files and folders. It gives their paths and leaves reading and writing to the app, apart from adding a folder.

mod files;
mod words;

pub use words::PickerWords;

use super::{
    Button, Checkbox, Column, Dialog, Dropdown, Sort, Status, Table, TextInput,
    dialog::{Answer, pressed},
    marks::{file, folder},
    menu, scroll,
    search::{self, lower},
};
use crate::theme::{Overrides, Theme, theme, usable};
use egui::{Align, Context, Key, Layout, Role, ScrollArea, Ui, Vec2, vec2};
use files::{Entry, Place, later, places, read, usable_name, visible};
use std::{
    collections::BTreeSet,
    ffi::OsString,
    fmt, io,
    path::{Path, PathBuf},
    sync::mpsc::Receiver,
    time::SystemTime,
};
use words::{ago, length};

/// The width of the whole and the height of the list.
const SIZE: Vec2 = vec2(760.0, 340.0);
/// What the window needs above and below the list, and the least height the list gets.
const AROUND: f32 = 250.0;
const LEAST: f32 = 120.0;
/// The widths of the places, the field to search in and the choice of a kind.
const PLACES: f32 = 150.0;
const SEARCH: f32 = 170.0;
const KINDS: f32 = 190.0;
/// The widths of the columns beside the names.
const TICK: f32 = 44.0;
const LENGTH: f32 = 90.0;
const CHANGED: f32 = 100.0;
/// The least room for the list in which it has the column with sizes, and the one with changes too.
const WITH_SIZE: f32 = 260.0;
const WITH_CHANGED: f32 = 380.0;

/// How a [`FilePicker`] was closed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Picked {
    /// Without choosing.
    Cancelled,
    /// With these paths: one, or more from [`FilePicker::open_many`].
    Paths(Vec<PathBuf>),
}

impl Picked {
    /// The path that was chosen, or the first of them.
    pub fn path(self) -> Option<PathBuf> {
        self.paths().into_iter().next()
    }
    /// All the paths that were chosen. None when it was cancelled.
    pub fn paths(self) -> Vec<PathBuf> {
        match self {
            Self::Cancelled => vec![],
            Self::Paths(paths) => paths,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Open,
    Many,
    Folder,
    Save,
}

/// Lets the user choose files or a folder, in a dialog inside the window. Needs the `file-picker` feature.
///
/// It gives your app the paths and does nothing to the files: reading and writing them is up to you. The one thing it can change
/// is to add a folder, when the user asks for it while saving or choosing a folder. Keep it for as long as it is
/// open, and draw it in every frame:
///
/// ```
/// # struct App { picker: Option<viewr::FilePicker> }
/// # impl App { fn draw(&mut self, ui: &mut egui::Ui) {
/// use viewr::{Button, FilePicker};
///
/// if Button::new("Open…").show(ui).clicked() {
///     self.picker = Some(FilePicker::open().kind("Images", &["png", "jpg"]).kind("All files", &[]));
/// }
/// if let Some(picker) = &mut self.picker
///     && let Some(picked) = picker.show(ui)
/// {
///     self.picker = None;
///     if let Some(path) = picked.path() {
///         println!("{}", path.display());
///     }
/// }
/// # } }
/// ```
///
/// Folders are read in the background, so that a slow one does not hold up the app. It needs the files of a computer, so it
/// does not work in a browser.
#[must_use = "nothing is drawn without `show`"]
pub struct FilePicker {
    mode: Mode,
    title: Option<String>,
    size: Option<Vec2>,
    kinds: Vec<(String, Vec<String>)>,
    words: PickerWords,
    over: Overrides,

    folder: PathBuf,
    entries: Vec<Entry>,
    /// The folder being read, and why the last one could not be.
    reading: Option<Receiver<io::Result<Vec<Entry>>>>,
    problem: Option<String>,
    places: Vec<Place>,
    finding: Option<Receiver<Vec<Place>>>,
    started: bool,

    kind: usize,
    hidden: bool,
    sort: Option<Sort>,
    selected: Option<OsString>,
    ticked: BTreeSet<OsString>,
    path: String,
    search: String,
    name: String,
    replacing: Option<PathBuf>,
    adds: Option<bool>,
    adding: Option<Adding>,
}

/// A folder that is being added.
#[derive(Default)]
struct Adding {
    name: String,
    problem: Option<String>,
    /// Since the last frame.
    refused: bool,
}

component!(container [] FilePicker);

impl fmt::Debug for FilePicker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FilePicker").field("mode", &self.mode).field("folder", &self.folder).finish_non_exhaustive()
    }
}

impl FilePicker {
    fn new(mode: Mode) -> Self {
        Self {
            mode,
            title: None,
            size: None,
            kinds: vec![],
            words: PickerWords::default(),
            over: Overrides::default(),
            folder: std::env::home_dir().or_else(|| std::env::current_dir().ok()).unwrap_or_else(|| "/".into()),
            entries: vec![],
            reading: None,
            problem: None,
            places: vec![],
            finding: None,
            started: false,
            kind: 0,
            hidden: false,
            sort: Some(Sort { column: usize::from(mode == Mode::Many), descending: false }),
            selected: None,
            ticked: BTreeSet::new(),
            path: String::new(),
            search: String::new(),
            name: String::new(),
            replacing: None,
            adds: None,
            adding: None,
        }
    }
    /// Chooses a file that exists.
    pub fn open() -> Self {
        Self::new(Mode::Open)
    }
    /// Chooses any number of files in one folder.
    pub fn open_many() -> Self {
        Self::new(Mode::Many)
    }
    /// Chooses a folder.
    pub fn folder() -> Self {
        Self::new(Mode::Folder)
    }
    /// Chooses where to save, starting from this name. It asks before giving the path of a file that exists.
    ///
    /// The name can come from outside your app, such as from a download: one with a path in it is refused, and never leads to
    /// another folder.
    pub fn save(name: impl Into<String>) -> Self {
        Self { name: name.into(), ..Self::new(Mode::Save) }
    }

    /// The title, instead of the word on the main button.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
    /// The folder it starts in, instead of the user's own. For a file, that is the folder it is in.
    pub fn start_in(mut self, folder: impl Into<PathBuf>) -> Self {
        let folder = folder.into();
        self.folder = match folder.parent() {
            Some(parent) if folder.is_file() => parent.to_owned(),
            _ => folder,
        };
        self
    }
    /// Shows only files with one of these endings, such as `"png"`, and all files when there are none. With more than one kind the
    /// user chooses, and the first is chosen at the start. When saving, a name without an ending gets the first of its kind.
    pub fn kind(mut self, name: impl Into<String>, endings: &[&str]) -> Self {
        let endings = endings.iter().map(|e| lower(e.trim_start_matches('.'))).collect();
        self.kinds.push((name.into(), endings));
        self
    }
    /// Adds a folder to the places on the left, before the others.
    pub fn place(mut self, name: impl Into<String>, folder: impl Into<PathBuf>) -> Self {
        self.places.push(Place { name: name.into(), path: folder.into() });
        self
    }
    /// Whether hidden files are shown at the start.
    pub fn hidden(mut self, shown: bool) -> Self {
        self.hidden = shown;
        self
    }
    /// Whether the user can add a folder. Without this, that is while saving and choosing a folder.
    pub fn new_folder(mut self, allowed: bool) -> Self {
        self.adds = Some(allowed);
        self
    }
    /// The width of the whole and the height of the list, in points. A smaller window makes both smaller.
    pub fn size(mut self, width: f32, list_height: f32) -> Self {
        self.size = usable(width).zip(usable(list_height)).map(Vec2::from);
        self
    }
    /// Changes what it says.
    pub fn words(mut self, change: impl FnOnce(&mut PickerWords)) -> Self {
        change(&mut self.words);
        self
    }

    /// Draws it, and returns what was chosen in the frame in which it is.
    pub fn show(&mut self, ui: &Ui) -> Option<Picked> {
        let ctx = ui.ctx();
        let t = self.over.clone().on(theme(ui));
        if !self.started {
            self.started = true;
            self.go(ctx, self.folder.clone());
            let words = self.words.clone();
            // Without them there is still the path to type in.
            self.finding = later(ctx, move || places(&words)).ok();
        }
        if let Some(found) = self.finding.as_ref().and_then(|f| f.try_recv().ok()) {
            self.places.extend(found);
            self.finding = None;
        }
        if let Some(read) = self.reading.as_ref().and_then(|r| r.try_recv().ok()) {
            self.reading = None;
            match read {
                Ok(entries) => self.entries = entries,
                Err(problem) => self.problem = Some(problem.to_string()),
            }
            self.order();
        }

        let word = match self.mode {
            Mode::Open | Mode::Many => &self.words.open,
            Mode::Folder => &self.words.choose,
            Mode::Save => &self.words.save,
        };
        let label = if self.ticked.is_empty() { word.clone() } else { format!("{word} ({})", self.ticked.len()) };
        let ready = match self.mode {
            Mode::Folder => self.problem.is_none(),
            Mode::Save => self.target().is_some() || self.selected_folder().is_some(),
            _ => self.selected.is_some() || !self.ticked.is_empty(),
        };
        let size = self.size.unwrap_or(SIZE * t.scaled(1.0));
        let mut dialog = Dialog::new(self.title.clone().unwrap_or_else(|| word.clone())).id("viewr.file_picker").width(size.x);
        dialog.over = self.over.clone();
        let mut picked = None;
        let height = size.y.min(ctx.content_rect().height() - t.scaled(AROUND)).max(LEAST);
        let answer =
            dialog.accept(label).ready(ready).cancel(self.words.cancel.clone()).show_with(ui, |ui| picked = self.contents(ui, &t, height));
        if self.replacing.is_none() && self.adding.is_none() {
            match answer {
                Some(Answer::Cancel) => return Some(Picked::Cancelled),
                Some(_) => picked = self.accept(ctx),
                None => {}
            }
        }

        if let Some(path) = &self.replacing {
            let name = visible(path.file_name().unwrap_or_default());
            let mut ask = Dialog::new(&self.words.replace_title).id("viewr.file_picker.replace").status(Status::Warn);
            ask.over = self.over.clone();
            let ask = ask.text(self.words.replace_text.replace("{}", &name)).accept(&self.words.replace).danger();
            match ask.cancel(&self.words.cancel).show(ui) {
                Some(Answer::Accept) => picked = self.replacing.take().map(|path| Picked::Paths(vec![path])),
                Some(_) => self.replacing = None,
                None => {}
            }
        }
        if self.adding.is_some() {
            self.add(ui);
        }
        picked
    }

    /// Asks for the name of a folder, makes it and enters it.
    fn add(&mut self, ui: &Ui) {
        let Some(mut adding) = self.adding.take() else { return };
        let name = adding.name.trim();
        let good = usable_name(name);
        let bad = (!good && !name.is_empty()).then(|| self.words.bad_name.clone()).or_else(|| adding.problem.clone());
        let mut dialog = Dialog::new(&self.words.new_folder).id("viewr.file_picker.new_folder").accept(&self.words.create).ready(good);
        dialog.over = self.over.clone();
        let answer = dialog.cancel(&self.words.cancel).show_with(ui, |ui| {
            let r = TextInput::new(&mut adding.name).hint(&self.words.folder_name).error(bad).autofocus().show(ui);
            if r.changed() {
                adding.problem = None;
            }
            // Enter takes the keyboard from the field, and a name that was refused is there to be corrected.
            if std::mem::take(&mut adding.refused) {
                r.request_focus();
            }
        });
        match answer {
            Some(Answer::Accept) => {
                let folder = self.folder.join(adding.name.trim());
                match std::fs::create_dir(&folder) {
                    Ok(()) => self.go(ui.ctx(), folder),
                    Err(problem) => self.adding = Some(Adding { problem: Some(problem.to_string()), refused: true, ..adding }),
                }
            }
            Some(_) => {}
            None => self.adding = Some(adding),
        }
    }

    /// The main button, or Enter.
    fn accept(&mut self, ctx: &Context) -> Option<Picked> {
        // A folder is entered, except when a folder is what is wanted.
        if self.mode != Mode::Folder
            && self.ticked.is_empty()
            && let Some(folder) = self.selected_folder()
        {
            self.go(ctx, folder);
            return None;
        }
        let paths = match self.mode {
            Mode::Many if !self.ticked.is_empty() => self.ticked.iter().map(|name| self.folder.join(name)).collect(),
            Mode::Open | Mode::Many => vec![self.folder.join(self.selected.as_ref()?)],
            Mode::Folder => vec![self.selected_folder().unwrap_or_else(|| self.folder.clone())],
            Mode::Save => {
                let path = self.target()?;
                if path.is_dir() {
                    self.go(ctx, path);
                    return None;
                }
                // Also a link that leads nowhere is something that would be replaced.
                if path.symlink_metadata().is_ok() {
                    self.replacing = Some(path);
                    return None;
                }
                vec![path]
            }
        };
        Some(Picked::Paths(paths))
    }

    /// The path to save to, when the name is one that a file can have.
    fn target(&self) -> Option<PathBuf> {
        let name = self.name.trim();
        if !usable_name(name) {
            return None;
        }
        let ending = self.kinds.get(self.kind).and_then(|(_, endings)| endings.first());
        Some(match ending {
            Some(ending) if Path::new(name).extension().is_none() => self.folder.join(format!("{name}.{ending}")),
            _ => self.folder.join(name),
        })
    }

    fn selected_folder(&self) -> Option<PathBuf> {
        let selected = self.selected.as_ref()?;
        self.entries.iter().find(|e| e.name == *selected && e.folder).map(|e| self.folder.join(&e.name))
    }

    /// Starts to read a folder.
    fn go(&mut self, ctx: &Context, folder: PathBuf) {
        self.folder = std::path::absolute(&folder).unwrap_or(folder);
        self.path = self.folder.display().to_string();
        self.entries.clear();
        self.ticked.clear();
        self.search.clear();
        (self.selected, self.problem) = (None, None);
        let folder = self.folder.clone();
        // One that is still being read is no longer waited for.
        match later(ctx, move || read(&folder)) {
            Ok(reading) => self.reading = Some(reading),
            Err(problem) => (self.reading, self.problem) = (None, Some(problem.to_string())),
        }
    }

    /// Folders come first in any order, and what is equal goes by its name.
    fn order(&mut self) {
        let Some(sort) = self.sort else { return };
        // The first column has the ticks when there are any.
        let column = sort.column.saturating_sub(usize::from(self.mode == Mode::Many));
        self.entries.sort_by(|a, b| {
            let by = match column {
                1 => sort.order(a.size.cmp(&b.size)),
                // How long ago, so the newest comes first.
                2 => sort.order(b.changed.cmp(&a.changed)),
                _ => sort.order(a.lower.cmp(&b.lower)),
            };
            b.folder.cmp(&a.folder).then(by).then_with(|| a.lower.cmp(&b.lower))
        });
    }

    fn fits(&self, entry: &Entry, search: &str) -> bool {
        if (entry.hidden && !self.hidden) || !entry.lower.contains(search) {
            return false;
        }
        if entry.folder {
            return true;
        }
        let endings = self.kinds.get(self.kind).map_or(&[][..], |(_, endings)| endings);
        let ends = |e: &String| entry.lower.strip_suffix(e.as_str()).is_some_and(|rest| rest.ends_with('.'));
        self.mode != Mode::Folder && (endings.is_empty() || endings.iter().any(ends))
    }

    fn contents(&mut self, ui: &mut Ui, t: &Theme, height: f32) -> Option<Picked> {
        let first = self.bar(ui, t);
        let mut picked = None;
        let places = t.scaled(PLACES).min(ui.available_width() / 3.0);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(vec2(places, height), Layout::top_down(Align::Min), |ui| {
                ui.set_min_size(vec2(places, height));
                self.places(ui, t, height);
            });
            ui.vertical(|ui| {
                ui.set_min_height(height);
                picked = self.list(ui, t, height, first);
            });
        });
        self.foot(ui, t);
        picked
    }

    /// The way up, the path and the search. Returns whether Enter was pressed in the search.
    fn bar(&mut self, ui: &mut Ui, t: &Theme) -> bool {
        let mut enter = false;
        ui.horizontal(|ui| {
            if ui.add_enabled(self.folder.parent().is_some(), Button::new(&self.words.up)).clicked()
                && let Some(parent) = self.folder.parent()
            {
                self.go(ui.ctx(), parent.to_owned());
            }
            let search = t.scaled(SEARCH).min(ui.available_width() / 3.0);
            let r = TextInput::new(&mut self.path).width(ui.available_width() - search - t.gap()).show(ui);
            if r.lost_focus() && entered(ui) {
                self.typed(ui.ctx());
            } else if r.lost_focus() {
                self.path = self.folder.display().to_string();
            }
            let mut search = TextInput::new(&mut self.search).hint(&self.words.search).width(search);
            if self.mode != Mode::Save {
                search = search.autofocus();
            }
            let r = search.show(ui);
            if r.changed() {
                self.selected = None;
            }
            enter = r.lost_focus() && entered(ui);
        });
        enter
    }

    /// Goes to a path that was typed: into a folder, or to a file.
    fn typed(&mut self, ctx: &Context) {
        let typed = PathBuf::from(self.path.trim());
        let home = typed.strip_prefix("~").ok().zip(std::env::home_dir()).map(|(rest, home)| home.join(rest));
        let path = self.folder.join(home.unwrap_or(typed));
        if let (Some(parent), Some(name), true) = (path.parent(), path.file_name(), path.is_file()) {
            self.go(ctx, parent.to_owned());
            if self.mode == Mode::Save {
                self.name = name.to_string_lossy().into_owned();
            }
            self.selected = Some(name.to_owned());
        } else {
            self.go(ctx, path);
        }
    }

    fn places(&mut self, ui: &mut Ui, t: &Theme, height: f32) {
        let mut to = None;
        scroll(ui, ScrollArea::vertical().id_salt("places").max_height(height), |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            for place in &self.places {
                let here = place.path == self.folder;
                let row = menu::Row { label: &place.name, open: here, fits: true, role: Role::Button, ..Default::default() };
                if menu::row(ui, t, row).clicked() {
                    to = Some(place.path.clone());
                }
            }
        });
        if let Some(to) = to {
            self.go(ui.ctx(), to);
        }
    }

    /// The files. `first` opens the selected one, or the first there is.
    fn list(&mut self, ui: &mut Ui, t: &Theme, height: f32, first: bool) -> Option<Picked> {
        let search = lower(self.search.trim());
        let shown: Vec<usize> = (0..self.entries.len()).filter(|&i| self.fits(&self.entries[i], &search)).collect();
        let mut selected = self.selected.as_ref().and_then(|s| shown.iter().position(|&i| self.entries[i].name == *s));
        let many = self.mode == Mode::Many;
        let mut columns = vec![];
        if many {
            columns.push(Column::new("").width(t.scaled(TICK)).unsorted());
        }
        columns.push(Column::new(&self.words.name));
        let room = ui.available_width();
        if room >= t.scaled(WITH_SIZE) {
            columns.push(Column::new(&self.words.size).width(t.scaled(LENGTH)).right());
        }
        if room >= t.scaled(WITH_CHANGED) {
            columns.push(Column::new(&self.words.changed).width(t.scaled(CHANGED)).right());
        }
        let empty = match &self.problem {
            Some(problem) => problem,
            None if self.reading.is_some() => &self.words.reading,
            None => &self.words.empty,
        };
        let now = SystemTime::now();
        // Each folder keeps how far it is scrolled.
        let table = Table::new(&columns).id(("viewr.file_picker", &self.folder)).height(height).empty(empty);
        let table = table.sort(&mut self.sort).select(&mut selected).show(ui, shown.len(), |row| {
            let entry = &self.entries[shown[row.index()]];
            if many {
                row.cell(|ui| {
                    let mut on = self.ticked.contains(&entry.name);
                    if !entry.folder && Checkbox::new(&mut on, "").show(ui).changed() {
                        if on {
                            self.ticked.insert(entry.name.clone())
                        } else {
                            self.ticked.remove(&entry.name)
                        };
                    }
                });
            }
            let parts = search::places(&entry.shown, [search.as_str()]);
            row.with_symbol(if entry.folder { folder } else { file }, entry.shown.clone(), &parts);
            row.text(if entry.folder { String::new() } else { length(entry.size) });
            row.text(entry.changed.map_or_else(String::new, |then| ago(&self.words, now, then)));
        });
        if table.sorted {
            self.order();
            return None;
        }
        let opened = table.opened.or_else(|| first.then(|| selected.unwrap_or(0)));
        if (table.selected || opened.is_some())
            && let Some(&i) = opened.or(selected).and_then(|row| shown.get(row))
        {
            let entry = &self.entries[i];
            if self.mode == Mode::Save && !entry.folder {
                self.name = entry.name.to_string_lossy().into_owned();
            }
            self.selected = Some(entry.name.clone());
            if opened.is_some() {
                // Always into a folder, also when a folder is what is wanted.
                if entry.folder {
                    self.go(ui.ctx(), self.folder.join(&entry.name));
                } else {
                    return self.accept(ui.ctx());
                }
            }
        }
        None
    }

    /// The name to save under, the hidden files and the kinds.
    fn foot(&mut self, ui: &mut Ui, t: &Theme) {
        if self.mode == Mode::Save {
            let bad = !self.name.trim().is_empty() && self.target().is_none();
            let bad = bad.then(|| self.words.bad_name.clone());
            let r = TextInput::new(&mut self.name).hint(&self.words.file_name).error(bad).autofocus().show(ui);
            if r.changed() {
                // From here on the button saves, rather than entering a folder.
                self.selected = None;
            }
        }
        let row = vec2(ui.available_width(), t.control_height());
        ui.allocate_ui_with_layout(row, Layout::left_to_right(Align::Center), |ui| {
            Checkbox::new(&mut self.hidden, &self.words.hidden).show(ui);
            let adds = self.adds.unwrap_or(matches!(self.mode, Mode::Save | Mode::Folder));
            // Not in a folder that could not be read.
            if adds && ui.add_enabled(self.problem.is_none(), Button::new(&self.words.new_folder)).clicked() {
                self.adding = Some(Adding::default());
            }
            if self.kinds.len() > 1 && self.mode != Mode::Folder {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let all: Vec<usize> = (0..self.kinds.len()).collect();
                    let width = t.scaled(KINDS).min(ui.available_width());
                    let kinds = &self.kinds;
                    if Dropdown::new(&mut self.kind, &all, |&i| kinds[i].0.clone()).width(width).show(ui).changed() {
                        // What is no longer shown is no longer chosen either.
                        self.selected = None;
                        self.ticked.clear();
                    }
                });
            }
        });
    }
}

/// Whether Enter was pressed, which the dialog does not see after this.
fn entered(ui: &Ui) -> bool {
    pressed(ui.ctx(), Key::Enter)
}

#[cfg(test)]
mod tests;
