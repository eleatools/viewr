//! Picking several, and the suggestions of a field.

use super::*;
use egui::Response;

const CITIES: [&str; 5] = ["Amsterdam", "Berlin", "Élée", "Lisbon", "Lublin"];

/// A press with the modifiers that go with it on a keyboard.
fn all_text() -> Vec<Event> {
    vec![Event::Key { key: Key::A, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::COMMAND }]
}

/// A window in which something is clicked and typed in.
struct Run<'a> {
    ctx: Context,
    draw: Box<dyn FnMut(&mut Ui) -> Response + 'a>,
    shapes: Vec<ClippedShape>,
    rect: Rect,
    /// Whether it was ever changed, and whether it has the keyboard.
    changed: bool,
    focus: bool,
}

impl<'a> Run<'a> {
    fn new(draw: impl FnMut(&mut Ui) -> Response + 'a) -> Self {
        let (ctx, draw) = (with(Theme::default()), Box::new(draw));
        let mut run = Self { ctx, draw, shapes: vec![], rect: Rect::NOTHING, changed: false, focus: false };
        run.step(vec![]);
        run
    }
    fn step(&mut self, events: Vec<Event>) {
        let Self { ctx, draw, rect, changed, focus, .. } = self;
        self.shapes = frame(ctx, events, |ui| {
            let r = draw(ui);
            (*rect, *focus) = (r.rect, r.has_focus());
            *changed |= r.changed();
        });
    }
    fn click_at(&mut self, at: Pos2) {
        // Long enough after the one before not to be counted with it.
        (0..30).for_each(|_| self.step(vec![]));
        self.step(button(at, true));
        self.step(button(at, false));
        (0..2).for_each(|_| self.step(vec![]));
    }
    fn click(&mut self, text: &str) {
        // The last one is in front.
        let at = texts(&self.shapes).into_iter().rfind(|(t, _)| t == text).unwrap_or_else(|| panic!("no {text}")).1.center();
        self.click_at(at);
    }
    fn open(&mut self) {
        self.click_at(self.rect.center());
    }
    fn key(&mut self, pressed: Key) {
        self.step(key(pressed));
        self.step(vec![]);
    }
    fn write(&mut self, text: &str) {
        self.step(vec![Event::Text(text.into())]);
        self.step(vec![]);
    }
    fn sees(&self, text: &str) -> bool {
        find(&texts(&self.shapes), text).is_some()
    }
    fn changed(&mut self) -> bool {
        std::mem::take(&mut self.changed)
    }
}

#[test]
fn any_number_can_be_picked_from_a_list_with_clicks_and_keys() {
    let chosen = std::cell::RefCell::new(vec!["Lisbon"]);
    let mut run = Run::new(|ui| List::many(&mut chosen.borrow_mut(), &CITIES, |s| s.to_string()).width(200.0).show(ui));
    run.click("Berlin");
    assert!(run.changed());
    assert_eq!(*chosen.borrow(), ["Lisbon", "Berlin"], "in the order they were picked");
    run.click("Lisbon");
    assert_eq!(*chosen.borrow(), ["Berlin"]);
    assert!(run.changed() && run.focus);

    // The keys go on from the row that was clicked, and change nothing by themselves.
    run.key(Key::ArrowDown);
    run.key(Key::ArrowDown);
    assert!(!run.changed(), "only another row");
    run.key(Key::Space);
    assert_eq!(*chosen.borrow(), ["Berlin", "Lublin"]);
    run.key(Key::Home);
    run.key(Key::Space);
    run.key(Key::Space);
    assert_eq!(*chosen.borrow(), ["Berlin", "Lublin"], "twice is as before");
    // Held down it does not flicker.
    let held = |repeat| Event::Key { key: Key::Space, physical_key: None, pressed: true, repeat, modifiers: Modifiers::NONE };
    run.step(vec![held(false)]);
    (0..5).for_each(|_| run.step(vec![held(true)]));
    assert_eq!(*chosen.borrow(), ["Berlin", "Lublin", "Amsterdam"]);
}

#[test]
fn a_list_of_several_moves_its_row_with_the_keyboard() {
    let (chosen, order) = (std::cell::RefCell::new(vec!["Berlin"]), std::cell::RefCell::new(CITIES.to_vec()));
    let mut run = Run::new(|ui| {
        let mut moved = None;
        let options = order.borrow().clone();
        let r = List::many(&mut chosen.borrow_mut(), &options, |s| s.to_string()).reorder(&mut moved).show(ui);
        if let Some(moved) = moved {
            moved.apply(&mut order.borrow_mut());
        }
        r
    });
    run.click("Amsterdam");
    for _ in 0..2 {
        run.step(vec![Event::Key { key: Key::ArrowDown, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::ALT }]);
    }
    assert_eq!(order.borrow()[..3], ["Berlin", "Élée", "Amsterdam"]);
    assert_eq!(*chosen.borrow(), ["Berlin", "Amsterdam"]);
    run.key(Key::Space);
    assert_eq!(*chosen.borrow(), ["Berlin"], "the keyboard went with the row");
}

#[test]
fn what_is_chosen_need_not_be_among_the_options_or_be_there_once() {
    let chosen = std::cell::RefCell::new(vec!["Gone", "Berlin", "Berlin"]);
    let options = std::cell::RefCell::new(CITIES.to_vec());
    let mut run = Run::new(|ui| List::many(&mut chosen.borrow_mut(), &options.borrow(), |s| s.to_string()).show(ui));
    run.click("Berlin");
    assert_eq!(*chosen.borrow(), ["Gone"]);
    run.key(Key::End);
    options.borrow_mut().truncate(1);
    run.key(Key::Space);
    assert_eq!(*chosen.borrow(), ["Gone", "Amsterdam"], "the last there is now");
    options.borrow_mut().clear();
    for k in [Key::ArrowDown, Key::Space, Key::End] {
        run.key(k);
    }
    assert_eq!(*chosen.borrow(), ["Gone", "Amsterdam"]);
}

#[test]
fn a_dropdown_of_several_stays_open_and_names_them() {
    for search in [false, true] {
        let chosen = std::cell::RefCell::new(vec![]);
        let mut run = Run::new(|ui| {
            let mut chosen = chosen.borrow_mut();
            let dropdown = Dropdown::many(&mut chosen, &CITIES, |s| s.to_string()).hint("No cities").width(220.0);
            if search { dropdown.search("Search") } else { dropdown }.show(ui)
        });
        assert!(run.sees("No cities"));
        run.open();
        run.click("Lisbon");
        assert!(run.changed());
        run.click("Berlin");
        assert!(run.sees("Lisbon, Berlin") && run.sees("Amsterdam"), "still open: {:?}", texts(&run.shapes));
        run.click("Lisbon");
        assert_eq!(*chosen.borrow(), ["Berlin"]);
        if search {
            // The keyboard is still in the field above the list.
            run.write("LI");
            assert!(!run.sees("Amsterdam"));
            run.key(Key::ArrowDown);
            run.key(Key::Enter);
            run.key(Key::ArrowDown);
            run.key(Key::Enter);
            assert_eq!(*chosen.borrow(), ["Berlin", "Lisbon", "Lublin"]);
        }
        run.changed();
        run.click_at(pos2(500.0, 700.0));
        assert!(!run.sees("Amsterdam") && !run.sees("Élée") && !run.changed(), "closed");
    }
}

#[test]
fn a_dropdown_names_no_more_than_it_has_room_for() {
    let many: Vec<usize> = (0..100_000).collect();
    let (mut chosen, named) = (many.clone(), std::cell::Cell::new(0));
    frame(&with(Theme::default()), vec![], |ui| {
        let name = |n: &usize| {
            named.set(named.get() + 1);
            format!("Option {n}")
        };
        Dropdown::many(&mut chosen, &many, name).width(300.0).show(ui);
    });
    assert!(named.get() < 1000, "{}", named.get());
}

/// A field that suggests cities.
fn field<'a>(value: &'a std::cell::RefCell<String>) -> Run<'a> {
    Run::new(|ui| TextInput::new(&mut value.borrow_mut()).suggestions(&CITIES).width(220.0).show(ui))
}

#[test]
fn a_field_suggests_what_has_the_text_in_it_and_keeps_any_other() {
    let value = std::cell::RefCell::new(String::new());
    let mut run = field(&value);
    assert!(!run.sees("Berlin"));
    run.open();
    assert!(CITIES.iter().all(|city| run.sees(city)), "a click shows all");
    run.write("li");
    let marked = |text: &str, part: &str| (text.to_owned(), vec![part.to_owned()]);
    assert_eq!(marks(&run.shapes), [marked("Berlin", "li"), marked("Lisbon", "Li"), marked("Lublin", "li")]);
    // Enter leaves the text as it was typed until the user goes to a row.
    run.changed();
    run.key(Key::Enter);
    assert!(!run.sees("Lisbon") && !run.changed() && !run.focus);
    assert_eq!(*value.borrow(), "li");

    run.open();
    run.write("s");
    run.key(Key::ArrowDown);
    run.key(Key::Enter);
    assert!(run.changed() && run.focus && !run.sees("Lublin"));
    assert_eq!(*value.borrow(), "Lisbon");
    run.write("!");
    assert_eq!(*value.borrow(), "Lisbon!", "the cursor is behind the text");
    assert!(!run.sees("Berlin"), "nothing has that in it");
}

#[test]
fn a_click_on_a_suggestion_takes_it_and_leaves_the_keyboard_in_the_field() {
    let value = std::cell::RefCell::new(String::new());
    let mut run = field(&value);
    run.open();
    run.write("él");
    run.click("Élée");
    assert!(run.focus && run.changed());
    assert_eq!(*value.borrow(), "Élée");
    run.write("s");
    assert_eq!(*value.borrow(), "Élées");
    // All of them again, whatever is in the field.
    run.open();
    run.click("Berlin");
    assert_eq!(*value.borrow(), "Berlin");
    // Not once it is typed in full, when there is nothing left to choose.
    run.step(all_text());
    run.write("Lisbon");
    assert_eq!(texts(&run.shapes).len(), 1, "{:?}", texts(&run.shapes));
}

#[test]
fn suggestions_go_away_with_escape_with_the_keyboard_and_with_a_click_beside_them() {
    let value = std::cell::RefCell::new(String::new());
    let mut run = field(&value);
    run.open();
    run.key(Key::Escape);
    assert!(!run.sees("Berlin") && run.focus, "the field keeps the keyboard");
    run.key(Key::ArrowDown);
    assert!(run.sees("Berlin"), "the down key shows them");
    run.key(Key::Tab);
    assert!(!run.sees("Berlin"));
    run.open();
    assert!(run.sees("Berlin"));
    run.click_at(pos2(500.0, 700.0));
    assert!(!run.sees("Berlin") && !run.focus);
    assert_eq!(*value.borrow(), "");
}

#[test]
fn in_a_dialog_the_keys_are_first_for_the_suggestions() {
    let (value, answers) = (std::cell::RefCell::new(String::new()), std::cell::RefCell::new(vec![]));
    let mut run = Run::new(|ui| {
        let mut field = None;
        let answer = Dialog::new("City").show_with(ui, |ui| {
            field = Some(TextInput::new(&mut value.borrow_mut()).suggestions(&CITIES).autofocus().show(ui));
        });
        answers.borrow_mut().extend(answer);
        field.expect("it is drawn")
    });
    (0..3).for_each(|_| run.step(vec![]));
    run.write("li");
    assert!(run.sees("Lublin"));
    run.key(Key::Escape);
    assert!(!run.sees("Lublin") && answers.borrow().is_empty(), "only the list");
    run.write("s");
    run.key(Key::ArrowDown);
    run.key(Key::Enter);
    assert_eq!((value.borrow().as_str(), answers.borrow().len()), ("Lisbon", 0), "only the row");
    run.key(Key::Enter);
    assert_eq!(*answers.borrow(), [Answer::Accept]);
    // With the list open and no row chosen, Enter is for the dialog too.
    run.open();
    run.write("x");
    run.step(all_text());
    run.write("b");
    assert!(run.sees("Berlin"));
    run.key(Key::Enter);
    assert_eq!(*answers.borrow(), [Answer::Accept; 2]);
    run.key(Key::Escape);
    assert_eq!(answers.borrow().last(), Some(&Answer::Cancel));
}

#[test]
fn passwords_and_fields_that_are_off_or_have_several_lines_suggest_nothing() {
    for kind in 0..3 {
        let mut value = String::new();
        let mut run = Run::new(|ui| {
            let field = TextInput::new(&mut value).suggestions(&CITIES);
            match kind {
                0 => field.password().show(ui),
                1 => field.lines(3).show(ui),
                _ => ui.add_enabled(false, field),
            }
        });
        run.open();
        run.write("li");
        assert!(!run.sees("Lisbon"), "{kind}");
    }
}

#[test]
fn suggestions_go_away_while_another_window_has_the_keyboard() {
    let (ctx, mut value) = (with(Theme::default()), String::new());
    let mut run = |focused, events| {
        let input =
            RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 800.0))), focused, events, ..Default::default() };
        let mut out = ctx.run_ui(input, |ui| _ = TextInput::new(&mut value).suggestions(&CITIES).autofocus().show(ui));
        out.textures_delta.clear();
        find(&texts(&out.shapes), "Lisbon").is_some()
    };
    (0..3).for_each(|_| _ = run(true, vec![]));
    run(true, vec![Event::Text("li".into())]);
    assert!(run(true, vec![]));
    (0..2).for_each(|_| _ = run(false, vec![]));
    assert!(!run(false, vec![]) && !run(true, vec![]));
    run(true, key(Key::ArrowDown));
    assert!(run(true, vec![]), "the field still has the keyboard");
}

#[test]
fn a_screen_reader_is_told_which_suggestion_the_keyboard_is_on() {
    let ctx = with(Theme::default());
    ctx.enable_accesskit();
    let mut value = String::new();
    let mut run = |events| {
        let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 800.0))), events, ..Default::default() };
        let mut out = ctx.run_ui(input, |ui| _ = TextInput::new(&mut value).suggestions(&CITIES).autofocus().show(ui));
        out.textures_delta.clear();
        out.platform_output.accesskit_update.unwrap()
    };
    (0..3).for_each(|_| _ = run(vec![]));
    run(vec![Event::Text("li".into())]);
    run(key(Key::ArrowDown));
    let update = run(vec![]);
    let node = |id| update.nodes.iter().find(|(other, _)| *other == id).map(|(_, node)| node).expect("it is there");
    let row = node(update.focus).active_descendant().expect("a row");
    assert_eq!(node(row).label(), Some("Berlin"));
}

#[test]
fn random_keys_clicks_and_lists_do_not_stop_the_program() {
    // The same numbers in every run, so that a failure can be found again.
    let mut seed = 2_463_534_242_u32;
    let mut random = |below: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize % below
    };
    let ctx = with(Theme::default());
    let words = ["", "a", "İ", "ΣΑΣ", "é👍", "م\u{202E}b", "line\nbreak", "aaaa", "\0", " "];
    let keys = [Key::ArrowDown, Key::ArrowUp, Key::Enter, Key::Escape, Key::Tab, Key::Space, Key::End, Key::PageDown, Key::Backspace];
    let (mut text, mut several) = (String::new(), vec![]);
    for _ in 0..8000 {
        // Another list in nearly every frame.
        let options: Vec<&str> = (0..random(9)).map(|_| words[random(words.len())]).collect();
        let at = pos2(random(300) as f32, random(330) as f32);
        let events = match random(5) {
            0 => key(keys[random(keys.len())]),
            1 => vec![Event::Text(words[random(words.len())].into())],
            2 => button(at, true),
            3 => button(at, false),
            _ => vec![Event::PointerMoved(at)],
        };
        frame(&ctx, events, |ui| {
            ui.set_max_width(200.0);
            TextInput::new(&mut text).suggestions(&options).show(ui);
            Dropdown::many(&mut several, &options, |s| s.to_string()).search("Search").show(ui);
            Dropdown::many(&mut several, &options, |s| s.to_string()).show(ui);
            List::many(&mut several, &options, |s| s.to_string()).show(ui);
        });
        if text.len() > 200 {
            text.clear();
        }
    }
}

#[test]
fn enter_that_picks_in_a_list_does_not_accept_the_dialog_it_is_in() {
    for kind in 0..4 {
        let (one, several) = (std::cell::RefCell::new("Élée"), std::cell::RefCell::new(vec![]));
        let answers = std::cell::RefCell::new(vec![]);
        let mut run = Run::new(|ui| {
            let mut field = None;
            let answer = Dialog::new("City").show_with(ui, |ui| {
                let (mut one, mut several) = (one.borrow_mut(), several.borrow_mut());
                let dropdown = if kind < 2 {
                    Dropdown::new(&mut *one, &CITIES, |s| s.to_string())
                } else {
                    Dropdown::many(&mut *several, &CITIES, |s| s.to_string())
                };
                field = Some(if kind % 2 == 0 { dropdown } else { dropdown.search("Search") }.show(ui));
            });
            answers.borrow_mut().extend(answer);
            field.expect("it is drawn")
        });
        (0..3).for_each(|_| run.step(vec![]));
        run.key(Key::Tab);
        run.key(Key::Enter);
        (0..3).for_each(|_| run.step(vec![]));
        assert!(run.sees("Lublin"), "open: {kind}");
        for _ in 0..2 {
            run.key(Key::ArrowDown);
        }
        run.key(Key::Enter);
        (0..3).for_each(|_| run.step(vec![]));
        assert!(run.changed(), "{kind}");
        assert_eq!(*answers.borrow(), [], "{kind}");
    }
}

#[test]
fn a_popover_stays_open_when_a_suggestion_in_it_is_clicked() {
    let value = std::cell::RefCell::new(String::new());
    let mut run = Run::new(|ui| {
        let r = Button::new("Where").show(ui);
        popover(ui, &r, |ui| {
            ui.label("Inside");
            TextInput::new(&mut value.borrow_mut()).hint("City").suggestions(&CITIES).show(ui);
        });
        r
    });
    run.open();
    run.click("City");
    run.click("Lisbon");
    assert_eq!(*value.borrow(), "Lisbon");
    assert!(run.sees("Inside") && !run.sees("Berlin"));
}
