use super::{
    files::{device, user_folders},
    *,
};
use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, epaint::ClippedShape};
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
    marks: Vec<(String, Vec<String>)>,
    picked: Option<Picked>,
}

impl Run {
    fn new(picker: FilePicker) -> Self {
        let ctx = Context::default();
        crate::install(&ctx, Theme::default());
        let mut run = Self { ctx, picker, time: 0.0, width: 900.0, texts: vec![], marks: vec![], picked: None };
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
        self.marks = crate::tests::marks(&out.shapes);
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
        let event = |pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE };
        self.frame(vec![event(true), event(false)]);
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
fn what_was_typed_is_marked_in_the_names() {
    let folder = Folder::new("marks");
    fs::write(folder.0.join("ÉLÉE\u{202E}.png"), "").unwrap();
    let mut run = Run::new(FilePicker::open().start_in(&folder.0));
    let mark = |text: &str, part: &str| (text.to_owned(), vec![part.to_owned()]);
    assert_eq!(run.marks, []);
    run.write(" PnG ");
    // A character that would not be seen is a dot in the name, and is found as one.
    assert_eq!(run.marks, [mark("b.png", "png"), mark("c.PNG", "PNG"), mark("ÉLÉE·.png", "png")]);
    run.picker.search = "élée·".into();
    run.settle();
    assert_eq!(run.marks, [mark("ÉLÉE·.png", "ÉLÉE·")]);
    run.picker.search = "nowhere".into();
    run.settle();
    assert_eq!(run.marks, []);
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

#[test]
fn a_name_cannot_pass_for_something_else() {
    let shown = |name: &str| visible(name.as_ref());
    assert_eq!(shown("a\nPress Replace"), "a·Press Replace");
    assert_eq!(shown("photo\u{202E}gnp.exe"), "photo·gnp.exe");
    assert_eq!(shown("été 数 می\u{200C}خواهم.txt"), "été 数 می\u{200C}خواهم.txt", "what words are written with stays");
    for name in ["", ".", "..", "../up", "/etc/passwd", "a\nb", "a\0b"] {
        assert!(!usable_name(name), "{name:?}");
    }
    assert!(usable_name("a..b") && usable_name(".hidden"));
    for name in ["NUL", "nul.txt", "Con .tar.gz", "COM1", "lpt9.log"] {
        assert!(device(name), "{name}");
        assert_eq!(usable_name(name), !cfg!(windows), "{name}");
    }
    for name in ["null", "console.txt", "COM", "COM10", "COM0", "a.nul", "LPTé"] {
        assert!(!device(name), "{name}");
    }
}

#[test]
fn a_suggested_name_does_not_lead_to_another_folder() {
    let folder = Folder::new("suggested");
    let mut run = Run::new(FilePicker::save("../out.txt").start_in(folder.0.join("Sub")));
    run.click("Save", 1);
    run.key(Key::Enter);
    assert_eq!(run.picked, None);
}
