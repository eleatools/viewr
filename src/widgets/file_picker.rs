//! Choosing files and folders. It gives their paths and leaves reading and writing to the app, apart from adding a folder.

use super::{
    Button, Checkbox, Column, Dialog, Dropdown, Sort, Status, Table, TextInput,
    dialog::Answer,
    marks::{file, folder},
    menu,
};
use crate::theme::{Overrides, Theme, theme, usable};
use egui::{Align, Color32, Context, Key, Layout, Modifiers, Role, ScrollArea, Ui, Vec2, vec2};
use std::{
    collections::BTreeSet,
    ffi::OsString,
    fmt, io,
    path::{Path, PathBuf},
    sync::mpsc::{Receiver, channel},
    time::SystemTime,
};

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

/// What a [`FilePicker`] says. Change it for an app in another language:
///
/// ```
/// let picker = viewr::FilePicker::open().words(|w| {
///     w.open = "Ouvrir".into();
///     w.cancel = "Annuler".into();
/// });
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
#[allow(missing_docs)]
pub struct PickerWords {
    pub open: String,
    pub choose: String,
    pub save: String,
    pub cancel: String,
    pub up: String,
    pub home: String,
    pub computer: String,
    pub search: String,
    pub hidden: String,
    pub new_folder: String,
    pub create: String,
    pub folder_name: String,
    pub file_name: String,
    pub name: String,
    pub size: String,
    pub changed: String,
    pub reading: String,
    pub empty: String,
    /// Under a name that cannot be given to a file or a folder.
    pub bad_name: String,
    pub replace: String,
    pub replace_title: String,
    /// `{}` stands for the name of the file.
    pub replace_text: String,
    /// How long ago a file was changed: less than a minute, and otherwise with `{}` in place of the number.
    pub now: String,
    pub minutes: String,
    pub hours: String,
    pub days: String,
    pub years: String,
}

impl Default for PickerWords {
    fn default() -> Self {
        Self {
            open: "Open".into(),
            choose: "Choose".into(),
            save: "Save".into(),
            cancel: "Cancel".into(),
            up: "Up".into(),
            home: "Home".into(),
            computer: "Computer".into(),
            search: "Search here".into(),
            hidden: "Hidden files".into(),
            new_folder: "New folder".into(),
            create: "Create".into(),
            folder_name: "Folder name".into(),
            file_name: "File name".into(),
            name: "Name".into(),
            size: "Size".into(),
            changed: "Changed".into(),
            reading: "Reading…".into(),
            empty: "Nothing here".into(),
            bad_name: "This name cannot be used".into(),
            replace: "Replace".into(),
            replace_title: "Replace the file?".into(),
            replace_text: "“{}” is already in this folder. What is in it now will be lost.".into(),
            now: "Just now".into(),
            minutes: "{} min ago".into(),
            hours: "{} h ago".into(),
            days: "{} d ago".into(),
            years: "{} y ago".into(),
        }
    }
}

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

#[derive(Debug, Clone)]
struct Entry {
    name: OsString,
    /// The name as it is shown, and as it is compared.
    shown: String,
    lower: String,
    folder: bool,
    hidden: bool,
    size: u64,
    changed: Option<SystemTime>,
}

#[derive(Debug, Clone)]
struct Place {
    name: String,
    path: PathBuf,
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
        let endings = endings.iter().map(|e| e.trim_start_matches('.').to_lowercase()).collect();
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
            let (send, receive) = channel();
            let (words, ctx) = (self.words.clone(), ctx.clone());
            self.finding = Some(receive);
            std::thread::spawn(move || {
                let _ = send.send(places(&words));
                ctx.request_repaint();
            });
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
            let name = path.file_name().unwrap_or_default().to_string_lossy();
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
        let (send, receive) = channel();
        // One that is still being read is no longer waited for.
        self.reading = Some(receive);
        let (folder, ctx) = (self.folder.clone(), ctx.clone());
        std::thread::spawn(move || {
            let _ = send.send(read(&folder));
            ctx.request_repaint();
        });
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
        ScrollArea::vertical().id_salt("places").max_height(height).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            for place in &self.places {
                let label = shortened(ui, t, &place.name, ui.available_width() - 2.0 * t.scaled(menu::PAD));
                let here = place.path == self.folder;
                let row = menu::Row { label: &label, open: here, role: Role::Button, ..Default::default() };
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
        let search = self.search.trim().to_lowercase();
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
            row.marked(entry.shown.clone(), if entry.folder { folder } else { file });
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
                self.name.clone_from(&entry.shown);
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

/// Whether a file or a folder can have this name.
fn usable_name(name: &str) -> bool {
    let forbidden = |c: char| std::path::is_separator(c) || c == '\0' || (cfg!(windows) && r#"<>:"|?*"#.contains(c));
    !name.is_empty() && name != "." && name != ".." && !name.contains(forbidden) && !(cfg!(windows) && name.ends_with('.'))
}

/// Whether Enter was pressed, which the dialog does not see after this.
fn entered(ui: &Ui) -> bool {
    ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter))
}

fn shortened(ui: &Ui, t: &Theme, text: &str, room: f32) -> String {
    let width = |text: &str| ui.painter().layout_no_wrap(text.to_owned(), t.text_font(), Color32::PLACEHOLDER).size().x;
    if width(text) <= room {
        return text.to_owned();
    }
    let mut kept: Vec<char> = text.chars().collect();
    while kept.pop().is_some() {
        let short: String = kept.iter().chain(&['…']).collect();
        if width(&short) <= room {
            return short;
        }
    }
    String::new()
}

fn read(folder: &Path) -> io::Result<Vec<Entry>> {
    let entry = |e: std::fs::DirEntry| {
        // What a link leads to, or the link itself when that is gone.
        let about = std::fs::metadata(e.path()).or_else(|_| e.metadata()).ok();
        let name = e.file_name();
        let shown = name.to_string_lossy().into_owned();
        Entry {
            lower: shown.to_lowercase(),
            hidden: shown.starts_with('.') || hidden(&e),
            shown,
            name,
            folder: about.as_ref().is_some_and(std::fs::Metadata::is_dir),
            size: about.as_ref().map_or(0, std::fs::Metadata::len),
            changed: about.and_then(|a| a.modified().ok()),
        }
    };
    Ok(std::fs::read_dir(folder)?.flatten().map(entry).collect())
}

#[cfg(windows)]
fn hidden(entry: &std::fs::DirEntry) -> bool {
    const HIDDEN: u32 = 0x2;
    entry.metadata().is_ok_and(|about| std::os::windows::fs::MetadataExt::file_attributes(&about) & HIDDEN != 0)
}

#[cfg(not(windows))]
fn hidden(_: &std::fs::DirEntry) -> bool {
    false
}

/// The user's folders and the drives.
fn places(words: &PickerWords) -> Vec<Place> {
    let mut places = vec![];
    if let Some(home) = std::env::home_dir() {
        places.push(Place { name: words.home.clone(), path: home.clone() });
        let named = |path: PathBuf| Some(Place { name: path.file_name()?.to_string_lossy().into_owned(), path });
        let config = std::env::var_os("XDG_CONFIG_HOME").map_or_else(|| home.join(".config"), PathBuf::from);
        // On Linux they have names in the user's language, which this file lists.
        let own = match std::fs::read_to_string(config.join("user-dirs.dirs")) {
            Ok(list) if !cfg!(any(windows, target_os = "macos")) => user_folders(&list, &home),
            _ => ["Desktop", "Documents", "Downloads", "Music", "Pictures", "Videos", "Movies"].map(|name| home.join(name)).into(),
        };
        places.extend(own.into_iter().filter(|path| *path != home && path.is_dir()).filter_map(named));
    }
    if cfg!(windows) {
        let drives = ('A'..='Z').map(|c| format!("{c}:\\")).filter(|drive| Path::new(drive).exists());
        places.extend(drives.map(|drive| Place { name: drive.clone(), path: drive.into() }));
    } else {
        places.push(Place { name: words.computer.clone(), path: "/".into() });
        let user = std::env::var("USER").unwrap_or_default();
        for root in [PathBuf::from("/run/media").join(&user), PathBuf::from("/media").join(&user), "/Volumes".into()] {
            // Without a name, these would be the folders of every user.
            if user.is_empty() && !root.starts_with("/Volumes") {
                continue;
            }
            let drives = read(&root).unwrap_or_default().into_iter().filter(|e| e.folder && !e.hidden);
            places.extend(drives.map(|e| Place { path: root.join(&e.name), name: e.shown }));
        }
    }
    places
}

/// The folders in the list that Linux desktops keep, which has lines such as `XDG_MUSIC_DIR="$HOME/Musique"`.
fn user_folders(list: &str, home: &Path) -> Vec<PathBuf> {
    ["DESKTOP", "DOCUMENTS", "DOWNLOAD", "MUSIC", "PICTURES", "VIDEOS"]
        .iter()
        .filter_map(|name| {
            let start = format!("XDG_{name}_DIR=");
            let value = list.lines().find_map(|line| line.trim().strip_prefix(&start))?.trim_matches('"');
            Some(match value.strip_prefix("$HOME") {
                Some(rest) => home.join(rest.trim_start_matches('/')),
                None => value.into(),
            })
        })
        .collect()
}

/// A size in words, such as 1.2 MB.
fn length(bytes: u64) -> String {
    const STEP: f64 = 1000.0;
    let (mut size, mut unit) = (bytes as f64, "B");
    for next in ["kB", "MB", "GB", "TB"] {
        // Not 1000.0 of one unit, but 1.0 of the next.
        if size < STEP - 0.05 {
            break;
        }
        (size, unit) = (size / STEP, next);
    }
    if unit == "B" { format!("{bytes} B") } else { format!("{size:.1} {unit}") }
}

/// How long ago something was. Unlike a date, it needs no time zone, which the standard library does not know.
fn ago(words: &PickerWords, now: SystemTime, then: SystemTime) -> String {
    const HOUR: u64 = 60;
    const DAY: u64 = 24 * HOUR;
    const YEAR: u64 = 365 * DAY;
    let minutes = now.duration_since(then).map_or(0, |d| d.as_secs() / 60);
    let (text, count) = match minutes {
        0 => (&words.now, 0),
        1..HOUR => (&words.minutes, minutes),
        HOUR..DAY => (&words.hours, minutes / HOUR),
        // Up to two years in days, as there is little between one and two.
        DAY.. if minutes < 2 * YEAR => (&words.days, minutes / DAY),
        _ => (&words.years, minutes / YEAR),
    };
    text.replace("{}", &count.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, PointerButton, Pos2, RawInput, Rect, Shape, epaint::ClippedShape};
    use std::{
        fs,
        time::{Duration, Instant},
    };

    /// A folder with files, which is removed at the end.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("viewr-{name}-{}", std::process::id()));
            fs::create_dir_all(path.join("Sub/inner")).unwrap();
            for (name, size) in [("b.png", 10), ("A.txt", 3000), ("c.PNG", 200), (".secret", 1), ("Sub/deep.txt", 5)] {
                fs::write(path.join(name), vec![0; size]).unwrap();
            }
            Self(path)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    struct Run {
        ctx: Context,
        picker: FilePicker,
        time: f64,
        width: f32,
        texts: Vec<(String, Rect)>,
        picked: Option<Picked>,
    }

    impl Run {
        fn new(picker: FilePicker) -> Self {
            let ctx = Context::default();
            crate::install(&ctx, Theme::default());
            let mut run = Self { ctx, picker, time: 0.0, width: 900.0, texts: vec![], picked: None };
            run.settle();
            run
        }
        fn frame(&mut self, events: Vec<Event>) {
            self.time += 0.05;
            let screen = Rect::from_min_size(Pos2::ZERO, vec2(self.width, 700.0));
            let input = RawInput { screen_rect: Some(screen), time: Some(self.time), events, ..Default::default() };
            let mut out = self.ctx.clone().run_ui(input, |ui| {
                let picked = self.picker.show(ui);
                self.picked = self.picked.take().or(picked);
            });
            out.textures_delta.clear();
            fn walk(shape: &Shape, to: &mut Vec<(String, Rect)>) {
                match shape {
                    Shape::Vec(all) => all.iter().for_each(|s| walk(s, to)),
                    Shape::Text(text) => to.push((text.galley.text().to_owned(), text.visual_bounding_rect())),
                    _ => {}
                }
            }
            self.texts.clear();
            out.shapes.iter().for_each(|ClippedShape { shape, .. }| walk(shape, &mut self.texts));
        }
        /// Until the folder is read and everything has its place.
        fn settle(&mut self) {
            let start = Instant::now();
            loop {
                (0..4).for_each(|_| self.frame(vec![]));
                if self.picker.reading.is_none() && self.picker.finding.is_none() {
                    return;
                }
                assert!(start.elapsed() < Duration::from_secs(20), "still reading");
                std::thread::sleep(Duration::from_millis(2));
            }
        }
        /// The last one, which is in front.
        fn at(&self, text: &str) -> Pos2 {
            let found = self.texts.iter().rev().find(|(t, _)| t == text);
            found.unwrap_or_else(|| panic!("no “{text}” in {:?}", self.texts)).1.center()
        }
        fn click(&mut self, text: &str, times: usize) {
            // Long enough after the one before not to be counted with it.
            self.time += 5.0;
            let pos = self.at(text);
            self.frame(vec![Event::PointerMoved(pos)]);
            for _ in 0..times {
                let button = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
                self.frame(vec![button(true), button(false)]);
            }
            self.settle();
        }
        fn write(&mut self, text: &str) {
            self.frame(vec![Event::Text(text.into())]);
            self.settle();
        }
        fn key(&mut self, key: Key) {
            self.frame(vec![Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }]);
            self.settle();
        }
        fn files(&self) -> Vec<&str> {
            let names = ["b.png", "A.txt", "c.PNG", ".secret", "Sub", "deep.txt", "inner"];
            self.texts.iter().map(|(t, _)| t.as_str()).filter(|t| names.contains(t)).collect()
        }
        fn paths(&mut self) -> Vec<PathBuf> {
            self.picked.take().expect("nothing was picked").paths()
        }
    }

    #[test]
    fn a_file_is_found_and_chosen() {
        let folder = Folder::new("open");
        let mut run = Run::new(FilePicker::open().start_in(&folder.0));
        assert_eq!(run.files(), ["Sub", "A.txt", "b.png", "c.PNG"], "folders first, without hidden files");
        run.click("Open", 1);
        assert_eq!(run.picked, None, "not before something is selected");
        run.click("b.png", 1);
        run.click("Open", 1);
        assert_eq!(run.paths(), [folder.0.join("b.png")]);
        run.click("Sub", 2);
        assert_eq!(run.files(), ["inner", "deep.txt"]);
        run.click("deep.txt", 2);
        assert_eq!(run.paths(), [folder.0.join("Sub/deep.txt")]);
        run.click("Up", 1);
        assert_eq!(run.picker.folder, folder.0);
        run.click("Hidden files", 1);
        assert!(run.files().contains(&".secret"));
        run.click("Size", 1);
        assert_eq!(run.files(), ["Sub", ".secret", "b.png", "c.PNG", "A.txt"]);
        run.click("Cancel", 1);
        assert_eq!(run.picked, Some(Picked::Cancelled));
    }

    #[test]
    fn typing_searches_and_enter_opens_the_first() {
        let folder = Folder::new("search");
        let mut run = Run::new(FilePicker::open().start_in(folder.0.join("A.txt")));
        run.write("su");
        assert_eq!(run.files(), ["Sub"]);
        run.key(Key::Enter);
        assert_eq!((run.picker.folder.clone(), run.picked.clone()), (folder.0.join("Sub"), None));
        run.click("Search here", 1);
        run.write("nothing like it");
        run.key(Key::Enter);
        assert_eq!(run.picked, None);
        // A path can be typed too.
        run.picker.path = folder.0.join("b.png").display().to_string();
        let ctx = run.ctx.clone();
        run.picker.typed(&ctx);
        run.settle();
        run.click("Open", 1);
        assert_eq!(run.paths(), [folder.0.join("b.png")]);
        run.picker.path = "no/such/folder".into();
        run.picker.typed(&ctx);
        run.settle();
        assert!(run.picker.problem.is_some() && run.files().is_empty());
        run.key(Key::Escape);
        assert_eq!(run.picked, Some(Picked::Cancelled));
    }

    #[test]
    fn kinds_leave_out_other_files() {
        let folder = Folder::new("kinds");
        let mut run = Run::new(FilePicker::open().start_in(&folder.0).kind("Images", &[".png"]).kind("All", &[]));
        assert_eq!(run.files(), ["Sub", "b.png", "c.PNG"]);
        run.click("Images", 1);
        run.click("All", 1);
        assert_eq!(run.files(), ["Sub", "A.txt", "b.png", "c.PNG"]);
    }

    #[test]
    fn many_files_are_ticked_and_a_folder_is_chosen() {
        let folder = Folder::new("many");
        let mut run = Run::new(FilePicker::open_many().start_in(&folder.0));
        for name in ["c.PNG", "A.txt"] {
            // The tick is at the start of the row.
            let left = run.texts.iter().find(|(t, _)| t == "Name").unwrap().1.left();
            let pos = Pos2::new(left - 35.0, run.at(name).y);
            run.time += 5.0;
            let button = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
            run.frame(vec![Event::PointerMoved(pos)]);
            run.frame(vec![button(true), button(false)]);
            run.settle();
        }
        run.click("Open (2)", 1);
        assert_eq!(run.paths(), [folder.0.join("A.txt"), folder.0.join("c.PNG")]);

        let mut run = Run::new(FilePicker::folder().start_in(&folder.0));
        assert_eq!(run.files(), ["Sub"]);
        run.click("Choose", 1);
        assert_eq!(run.paths(), std::slice::from_ref(&folder.0), "the one it is in");
        run.click("Sub", 1);
        run.click("Choose", 1);
        assert_eq!(run.paths(), [folder.0.join("Sub")]);
    }

    #[test]
    fn saving_asks_before_it_replaces_and_never_writes() {
        let folder = Folder::new("save");
        let mut run = Run::new(FilePicker::save("new").start_in(&folder.0).kind("Text", &["txt"]));
        run.key(Key::Enter);
        assert_eq!(run.paths(), [folder.0.join("new.txt")], "with the ending of its kind");
        assert!(!folder.0.join("new.txt").exists());

        run.click("A.txt", 1);
        assert_eq!(run.picker.name, "A.txt");
        run.click("Save", 1);
        assert_eq!(run.picked, None);
        run.key(Key::Enter);
        assert!(run.picker.replacing.is_some() && run.picked.is_none(), "Enter does not replace");
        run.key(Key::Escape);
        assert!(run.picker.replacing.is_none() && run.picked.is_none(), "Escape only goes back");
        run.click("Save", 1);
        run.click("Replace", 1);
        assert_eq!(run.paths(), [folder.0.join("A.txt")]);
        assert_eq!(fs::read(folder.0.join("A.txt")).unwrap().len(), 3000);

        for (name, good) in
            [("a", true), ("a.b", true), ("é ü", true), ("", false), ("  ", false), ("..", false), ("a/b", false), ("a\0", false)]
        {
            run.picker.name = name.into();
            assert_eq!(run.picker.target().is_some(), good, "{name:?}");
        }
    }

    #[test]
    fn a_folder_is_added_and_entered() {
        let folder = Folder::new("add");
        let mut run = Run::new(FilePicker::save("new.txt").start_in(&folder.0));
        run.click("New folder", 1);
        run.write("a/b");
        run.key(Key::Enter);
        assert!(run.picker.adding.is_some() && run.picked.is_none());
        run.key(Key::Escape);
        assert!(run.picker.adding.is_none() && run.picked.is_none(), "Escape only goes back");

        run.click("New folder", 1);
        run.write("Sub");
        run.key(Key::Enter);
        assert!(run.picker.adding.as_ref().unwrap().problem.is_some(), "there is one already");
        assert_eq!(run.picker.folder, folder.0);
        run.write("way");
        run.click("Create", 1);
        assert_eq!((run.picker.folder.clone(), run.picker.adding.is_none()), (folder.0.join("Subway"), true));
        assert!(folder.0.join("Subway").is_dir());
        run.click("Save", 1);
        assert_eq!(run.paths(), [folder.0.join("Subway/new.txt")]);

        let has = |picker: FilePicker| Run::new(picker.start_in(&folder.0)).texts.iter().any(|(t, _)| t == "New folder");
        assert!(has(FilePicker::folder()) && has(FilePicker::open().new_folder(true)));
        assert!(!has(FilePicker::open()) && !has(FilePicker::save("a").new_folder(false)));
    }

    #[test]
    fn words_folders_and_lengths_are_right() {
        assert_eq!([0, 999, 1000, 999_949, 999_950, 1_500_000].map(length), ["0 B", "999 B", "1.0 kB", "999.9 kB", "1.0 MB", "1.5 MB"]);
        let (words, now) = (PickerWords::default(), SystemTime::now());
        let past = |minutes: u64| ago(&words, now, now - Duration::from_secs(60 * minutes));
        assert_eq!([past(0), past(59), past(60), past(1440)], ["Just now", "59 min ago", "1 h ago", "1 d ago"]);
        assert_eq!([past(700 * 1440), past(800 * 1440)], ["700 d ago", "2 y ago"]);
        assert_eq!(ago(&words, now, now + Duration::from_secs(500)), "Just now", "a clock that was set back");
        let list = "# XDG_MUSIC_DIR=\"no\"\nXDG_DESKTOP_DIR=\"$HOME/Bureau\"\nXDG_MUSIC_DIR=\"/data/Musique\"\n";
        assert_eq!(user_folders(list, Path::new("/home/a")), [Path::new("/home/a/Bureau"), Path::new("/data/Musique")]);
    }

    #[test]
    fn a_narrow_window_keeps_the_names_whole() {
        let folder = Folder::new("narrow");
        let mut run = Run::new(FilePicker::open().start_in(&folder.0));
        let has = |run: &Run, text: &str| run.texts.iter().any(|(t, _)| t == text);
        assert!(has(&run, "Size") && has(&run, "Changed"));
        run.width = 540.0;
        run.settle();
        assert!(has(&run, "Size") && !has(&run, "Changed") && has(&run, "A.txt"));
        run.width = 420.0;
        run.settle();
        assert!(!has(&run, "Size") && has(&run, "A.txt"));
    }

    #[test]
    fn no_window_is_too_small_for_it() {
        let folder = Folder::new("small");
        let mut run = Run::new(FilePicker::save("x").start_in(&folder.0).kind("A", &[]).kind("B", &["b"]));
        for size in (0..60).rev().map(|i| i as f32 * 12.0) {
            for screen in [vec2(size, 700.0), vec2(900.0, size), vec2(size, size)] {
                let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, screen)), ..Default::default() };
                let mut out = run.ctx.clone().run_ui(input, |ui| _ = run.picker.show(ui));
                out.textures_delta.clear();
            }
        }
    }
}
