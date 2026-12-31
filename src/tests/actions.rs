//! Actions: their keys, menus and palette.

use super::*;
use egui::os::OperatingSystem;

const CTRL: Modifiers = Modifiers { ctrl: true, command: true, ..Modifiers::NONE };
const SHIFT: Modifiers = Modifiers::SHIFT;

fn press(modifiers: Modifiers, key: Key) -> Vec<Event> {
    [true, false].map(|pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers }).into()
}

fn declared() -> Vec<Action<&'static str>> {
    vec![
        Action::new("save", "Save").group("File").keys(Modifiers::COMMAND, Key::S),
        Action::new("as", "Save as…").group("File").keys(Modifiers::COMMAND | SHIFT, Key::S),
        Action::new("off", "Print").group("File").keys(Modifiers::COMMAND, Key::P).enabled(false),
        Action::new("bar", "Show sidebar").group("View").keys(Modifiers::COMMAND, Key::B).checked(true),
        Action::new("delete", "Delete").keys(Modifiers::NONE, Key::Delete).keys(Modifiers::COMMAND, Key::D).danger(),
        Action::new("help", "Help").keys(Modifiers::NONE, Key::F1),
        Action::new("one", "First tab").keys(Modifiers::COMMAND, Key::Num1),
        Action::new("undo", "Undo").keys(Modifiers::COMMAND, Key::Z),
        Action::new("enter", "Open").keys(Modifiers::NONE, Key::Enter),
    ]
}

/// The default theme, with keys written the same way wherever the tests run: a Mac has its own.
fn on(os: OperatingSystem) -> Context {
    let ctx = with(Theme::default());
    ctx.set_os(os);
    ctx
}

/// A window with a field, a button and the actions.
struct App {
    ctx: Context,
    text: String,
    actions: Vec<Action<&'static str>>,
    shapes: Vec<ClippedShape>,
    focus: Option<bool>,
}

impl App {
    fn new() -> Self {
        Self { ctx: on(OperatingSystem::Nix), text: String::new(), actions: declared(), shapes: vec![], focus: None }
    }
    /// Gives the keyboard to the field, or to the button.
    fn focused(field: bool) -> Self {
        let mut app = Self::new();
        app.focus = Some(field);
        app.run(vec![]);
        app.focus = None;
        app.run(vec![]);
        app
    }
    fn run(&mut self, events: Vec<Event>) -> Option<&'static str> {
        let mut asked = None;
        let Self { ctx, text, actions, focus, .. } = self;
        self.shapes = frame(ctx, events, |ui| {
            let actions = Actions::new(ui, actions.clone()).palette(Modifiers::COMMAND, Key::K);
            let field = TextInput::new(text).show(ui);
            let button = Button::new("Button").show(ui);
            match focus {
                Some(true) => field.request_focus(),
                Some(false) => button.request_focus(),
                None => {}
            }
            asked = actions.show(ui);
        });
        asked
    }
    fn press(&mut self, modifiers: Modifiers, key: Key) -> Option<&'static str> {
        self.run(press(modifiers, key))
    }
    fn open(&mut self) {
        assert_eq!(self.press(CTRL, Key::K), None);
        (0..2).for_each(|_| _ = self.run(vec![]));
        assert!(self.is_open());
    }
    fn is_open(&self) -> bool {
        self.sees("Search actions") || self.sees("Ctrl+B")
    }
    fn sees(&self, text: &str) -> bool {
        find(&texts(&self.shapes), text).is_some()
    }
    fn write(&mut self, text: &str) {
        self.run(vec![Event::Text(text.into())]);
        self.run(vec![]);
    }
}

#[test]
fn keys_do_what_they_were_declared_for() {
    let mut app = App::new();
    assert_eq!(app.press(CTRL, Key::S), Some("save"));
    assert_eq!(app.run(vec![]), None, "once");
    assert_eq!(app.press(CTRL | SHIFT, Key::S), Some("as"));
    assert_eq!(app.press(CTRL | Modifiers::ALT, Key::S), None);
    assert_eq!(app.press(Modifiers::NONE, Key::S), None);
    assert_eq!(app.press(CTRL, Key::P), None, "switched off");
    assert_eq!(app.press(Modifiers::NONE, Key::Delete), Some("delete"));
    assert_eq!(app.press(CTRL, Key::D), Some("delete"), "the second keys");
    // Without its own action, Ctrl+Shift+S is still not Ctrl+S.
    app.actions.truncate(1);
    assert_eq!(app.press(CTRL | SHIFT, Key::S), None);
}

#[test]
fn shift_matters_for_digits_only_where_it_is_declared() {
    let mut app = App::new();
    // How Ctrl+1 is typed on an AZERTY keyboard.
    assert_eq!(app.press(CTRL | SHIFT, Key::Num1), Some("one"));
    assert_eq!(app.press(CTRL, Key::Num1), Some("one"));
    app.actions.push(Action::new("shifted", "Shifted").keys(Modifiers::COMMAND | SHIFT, Key::Num1));
    assert_eq!(app.press(CTRL | SHIFT, Key::Num1), Some("shifted"));
    assert_eq!(app.press(CTRL, Key::Num1), Some("one"));
}

#[test]
fn of_two_actions_with_the_same_keys_the_one_that_can_be_done_is() {
    let mut app = App::new();
    app.actions.push(Action::new("other", "Other").keys(Modifiers::COMMAND, Key::P));
    assert_eq!(app.press(CTRL, Key::P), Some("other"));
}

#[test]
fn a_field_keeps_the_keys_it_types_and_edits_with() {
    let mut app = App::focused(true);
    app.write("abc");
    assert_eq!(app.press(Modifiers::NONE, Key::Delete), None);
    assert_eq!(app.press(CTRL, Key::Z), None);
    assert_eq!(app.press(CTRL, Key::S), Some("save"));
    assert_eq!(app.press(Modifiers::NONE, Key::F1), Some("help"));
    // egui's field would delete up to the end of the line.
    app.press(Modifiers::NONE, Key::Home);
    let before = app.text.clone();
    app.open();
    assert_eq!(app.text, before);
    // AltGr types signs on Windows, where it comes as Ctrl with Alt.
    let mut app = App::focused(true);
    app.actions.push(Action::new("sign", "Sign").keys(Modifiers::CTRL | Modifiers::ALT, Key::E));
    app.ctx.set_os(OperatingSystem::Windows);
    assert_eq!(app.press(CTRL | Modifiers::ALT, Key::E), None);
    app.ctx.set_os(OperatingSystem::Nix);
    assert_eq!(app.press(CTRL | Modifiers::ALT, Key::E), Some("sign"));
}

#[test]
fn a_button_keeps_enter() {
    assert_eq!(App::new().press(Modifiers::NONE, Key::Enter), Some("enter"));
    let mut app = App::focused(false);
    assert_eq!(app.press(Modifiers::NONE, Key::Enter), None);
    assert_eq!(app.press(Modifiers::NONE, Key::Delete), Some("delete"));
}

#[test]
fn keys_do_nothing_behind_a_dialog_or_where_all_is_switched_off() {
    let ctx = with(Theme::default());
    let run = |events, dialog: bool, enabled: bool| {
        let mut asked = None;
        let shapes = frame(&ctx, events, |ui| {
            if !enabled {
                ui.disable();
            }
            let actions = Actions::new(ui, declared()).palette(Modifiers::COMMAND, Key::K);
            if dialog {
                Dialog::new("Dialog").show(ui);
            }
            asked = actions.show(ui);
        });
        (asked, find(&texts(&shapes), "Search actions").is_some())
    };
    (0..3).for_each(|_| _ = run(vec![], true, true));
    assert_eq!(run(press(CTRL, Key::S), true, true).0, None);
    run(press(CTRL, Key::K), true, true);
    assert!(!run(vec![], true, true).1);
    (0..2).for_each(|_| _ = run(vec![], false, true));
    assert_eq!(run(press(CTRL, Key::S), false, false).0, None);
    assert_eq!(run(press(CTRL, Key::S), false, true).0, Some("save"));
}

#[test]
fn the_palette_finds_and_does_an_action() {
    let mut app = App::new();
    app.open();
    for text in ["File", "Save", "Ctrl+S", "Ctrl+Shift+S", "View", "Show sidebar", "Print"] {
        assert!(app.sees(text), "{text}");
    }
    // Other keys wait until it is closed.
    assert_eq!(app.press(CTRL, Key::S), None);
    app.write("side VIEW");
    assert!(app.sees("Show sidebar") && !app.sees("Save"));
    assert_eq!(app.press(Modifiers::NONE, Key::Enter), Some("bar"));
    app.run(vec![]);
    assert!(!app.is_open());

    // It starts afresh. What starts with the text comes first, then words that do.
    app.actions.insert(0, Action::new("reset", "Reset"));
    app.actions.insert(0, Action::new("close", "Do not save"));
    app.open();
    app.write("s");
    assert_eq!(app.press(Modifiers::NONE, Key::Enter), Some("save"));
}

#[test]
fn the_keys_of_the_palette_move_and_close_it() {
    let mut app = App::new();
    app.open();
    app.press(Modifiers::NONE, Key::ArrowDown);
    assert_eq!(app.press(Modifiers::NONE, Key::Enter), Some("as"));
    app.run(vec![]);
    app.open();
    (0..2).for_each(|_| _ = app.press(Modifiers::NONE, Key::ArrowDown));
    assert_eq!(app.press(Modifiers::NONE, Key::Enter), None, "switched off");
    assert!(app.is_open());
    (0..99).for_each(|_| _ = app.press(Modifiers::NONE, Key::ArrowDown));
    assert_eq!(app.press(Modifiers::NONE, Key::Enter), Some("enter"), "the last");
    for keys in [press(Modifiers::NONE, Key::Escape), press(CTRL, Key::K), button(pos2(5.0, 790.0), true)] {
        app.run(vec![]);
        app.open();
        assert_eq!(app.run(keys), None);
        app.run(button(pos2(5.0, 790.0), false));
        app.run(vec![]);
        assert!(!app.is_open());
    }
    app.open();
    app.write("nowhere");
    assert!(app.sees("Nothing found"));
    assert_eq!(app.press(Modifiers::NONE, Key::Enter), None);
}

#[test]
fn enter_does_the_first_action_that_can_be_done() {
    let mut app = App::new();
    app.actions[0] = Action::new("save", "Save").enabled(false);
    app.open();
    assert_eq!(app.press(Modifiers::NONE, Key::Enter), Some("as"));
    app.run(vec![]);
    app.open();
    app.write("sa");
    assert_eq!(app.press(Modifiers::NONE, Key::Enter), Some("as"));
}

#[test]
fn a_click_in_the_palette_does_an_action() {
    for (label, id) in [("Save as…", Some("as")), ("Print", None)] {
        let mut app = App::new();
        app.open();
        let at = place(&app.shapes, label);
        app.run(button(at, true));
        assert_eq!(app.run(button(at, false)), id);
        app.run(vec![]);
        assert_eq!(app.is_open(), id.is_none());
    }
}

#[test]
fn the_palette_gives_the_keyboard_back() {
    for close in [Key::Escape, Key::Enter] {
        let mut app = App::focused(true);
        app.write("a");
        app.open();
        app.write("sa");
        assert_eq!(app.text, "a");
        app.press(Modifiers::NONE, close);
        (0..2).for_each(|_| _ = app.run(vec![]));
        app.write("b");
        assert_eq!(app.text, "ab");
    }
}

#[test]
fn keys_that_are_held_down_neither_choose_nor_flicker() {
    let mut app = App::new();
    // egui tells by itself that a key which is not let go is held down.
    let down = |key, modifiers| vec![Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }];
    assert_eq!(app.run(down(Key::Enter, Modifiers::NONE)), Some("enter"));
    for _ in 0..4 {
        app.run(down(Key::K, CTRL));
    }
    assert_eq!(app.run(down(Key::Enter, Modifiers::NONE)), None);
    app.run(vec![]);
    assert!(app.is_open());
}

#[test]
fn a_menu_takes_all_from_the_declaration() {
    let ctx = on(OperatingSystem::Nix);
    let mut asked = None;
    let mut run = |events| {
        frame(&ctx, events, |ui| {
            let mut actions = Actions::new(ui, declared());
            for id in ["save", "off", "bar"] {
                assert!(actions.item(ui, id).is_some());
            }
            assert!(actions.item(ui, "unknown").is_none());
            asked = actions.show(ui).or(asked);
        })
    };
    let shapes = run(vec![]);
    let texts = texts(&shapes);
    assert!(["Save", "Ctrl+S", "Print", "Ctrl+P", "Show sidebar"].iter().all(|text| find(&texts, text).is_some()));
    let click = |at| [button(at, true), button(at, false)].concat();
    run(click(place(&shapes, "Print")));
    run(click(place(&shapes, "Show sidebar")));
    run(vec![]);
    assert_eq!(asked, Some("bar"));
}

#[test]
fn a_button_opens_the_palette_with_words_and_width_of_the_app() {
    let ctx = with(Theme::default());
    let run = |open: bool, width: f32| {
        texts(&frame(&ctx, vec![], |ui| {
            let actions = Actions::new(ui, declared()).hint("Suchen").width(width);
            if open {
                actions.open(ui);
            }
            actions.show(ui);
        }))
    };
    assert!(find(&run(false, 300.0), "Suchen").is_none());
    let left = |texts: Vec<(String, Rect)>| find(&texts, "Suchen").unwrap().left();
    run(true, 300.0);
    run(false, 300.0);
    let narrow = left(run(false, 300.0));
    run(false, 500.0);
    assert!(left(run(false, 500.0)) < narrow - 50.0);
}

#[test]
fn a_dialog_opened_from_the_palette_keeps_the_keyboard() {
    let ctx = with(Theme::default());
    let (mut behind, mut name, mut asking) = (String::new(), String::new(), false);
    let mut run = |events: Vec<Event>, first: bool| {
        frame(&ctx, events, |ui| {
            let actions = Actions::new(ui, [Action::new(1, "Rename")]).palette(Modifiers::COMMAND, Key::K);
            let field = TextInput::new(&mut behind).show(ui);
            if first {
                field.request_focus();
            }
            asking |= actions.show(ui).is_some();
            if asking {
                Dialog::new("Rename").show_with(ui, |ui| _ = TextInput::new(&mut name).autofocus().show(ui));
            }
        });
    };
    run(vec![], true);
    for events in [vec![], press(CTRL, Key::K), vec![], vec![], press(Modifiers::NONE, Key::Enter), vec![], vec![], vec![], vec![]] {
        run(events, false);
    }
    run(vec![Event::Text("new".into())], false);
    assert_eq!((behind.as_str(), name.as_str()), ("", "new"));
}

#[test]
fn keys_are_written_as_the_system_has_them() {
    for (os, keys) in [(OperatingSystem::Windows, vec!["Ctrl+S"]), (OperatingSystem::Mac, vec!["⌘S", "Cmd+S"])] {
        let ctx = on(os);
        let shapes = frame(&ctx, vec![], |ui| {
            let mut actions = Actions::new(ui, declared());
            actions.item(ui, "save");
            actions.show(ui);
        });
        let texts = texts(&shapes);
        assert!(keys.iter().any(|keys| find(&texts, keys).is_some()), "{texts:?}");
    }
}

#[test]
fn the_palette_marks_each_word_that_was_typed() {
    let mut app = App::new();
    app.open();
    assert_eq!(marks(&app.shapes), [], "nothing was typed");
    app.write("  FI sa ");
    let p = Theme::default().palette;
    let mark = |text: &str, part: &str| (text.to_owned(), vec![part.to_owned()]);
    let expected = [mark("File", "Fi"), mark("Save", "Sa"), mark("File", "Fi"), mark("Save as…", "Sa")];
    assert_eq!(marks(&app.shapes), expected, "in the group and in the text");

    // The rest of an action that destroys something keeps its colour.
    app.press(CTRL, Key::A);
    app.write("ele");
    assert_eq!(marks(&app.shapes), [mark("Delete", "ele")]);
    let deletes = app.shapes.iter().filter_map(|s| if let Shape::Text(t) = &s.shape { Some(&t.galley.job) } else { None });
    // Its keys are written the same, without a mark.
    let delete = deletes.into_iter().find(|job| job.text == "Delete" && job.sections.len() > 1).unwrap();
    assert_eq!(delete.sections.iter().map(|s| s.format.color).collect::<Vec<_>>(), [p.error, p.text, p.error]);
}

#[test]
fn a_mark_shows_where_the_text_of_an_action_is_cut_off() {
    let mut app = App::new();
    app.actions = vec![Action::new("long", format!("{}needle", "word ".repeat(60))).group("Group")];
    app.open();
    app.write("needle");
    let marks = marks(&app.shapes);
    assert_eq!(marks.len(), 1);
    assert_eq!(marks[0].1, ["…"]);
}
