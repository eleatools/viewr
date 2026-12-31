//! Moving rows and tabs, and tabs that close and scroll.

use super::*;

fn drag(from: Pos2, over: &[Pos2]) -> Vec<Vec<Event>> {
    let moves = over.iter().map(|at| vec![Event::PointerMoved(*at)]);
    [button(from, true)].into_iter().chain(moves).collect()
}

fn alt(key: Key) -> Vec<Event> {
    [true, false].map(|pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::ALT }).into()
}

/// An app with names in a list or in tabs, which does what it is told.
struct App {
    ctx: Context,
    names: Vec<String>,
    chosen: String,
    draw: fn(&mut Ui, &mut String, &[String], &mut Option<usize>, &mut Option<Moved>),
    closed: Option<usize>,
    moves: Vec<Moved>,
    shapes: Vec<ClippedShape>,
}

impl App {
    fn new(draw: fn(&mut Ui, &mut String, &[String], &mut Option<usize>, &mut Option<Moved>), names: &[&str]) -> Self {
        let names: Vec<String> = names.iter().map(|name| name.to_string()).collect();
        let (ctx, chosen) = (with(Theme::default()), names[0].clone());
        let mut app = Self { ctx, names, chosen, draw, closed: None, moves: vec![], shapes: vec![] };
        (0..3).for_each(|_| app.run(vec![]));
        app
    }
    fn list(names: &[&str]) -> Self {
        Self::new(
            |ui, chosen, names, _, moved| {
                egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                    List::new(chosen, names, |name| name.clone()).reorder(moved).show(ui);
                });
            },
            names,
        )
    }
    fn tabs(names: &[&str]) -> Self {
        let draw = |ui: &mut Ui, chosen: &mut String, names: &[String], closed: &mut Option<usize>, moved: &mut Option<Moved>| {
            Tabs::new(chosen, names, |name| name.clone()).close(closed).reorder(moved).scroll().show(ui);
        };
        Self::new(draw, names)
    }
    fn run(&mut self, events: Vec<Event>) {
        let Self { ctx, names, chosen, draw, closed, moves, shapes } = self;
        let mut moved = None;
        *shapes = frame(ctx, events, |ui| draw(ui, chosen, names, closed, &mut moved));
        if let Some(moved) = moved {
            moved.apply(names);
            moves.push(moved);
        }
        assert!(!format!("{shapes:?}").contains("use of"), "two have the same id");
    }
    fn all(&mut self, frames: Vec<Vec<Event>>) {
        frames.into_iter().for_each(|events| self.run(events));
    }
    fn at(&self, name: &str) -> Pos2 {
        place(&self.shapes, name)
    }
    /// Whether it can be seen, not only drawn.
    fn seen(&self, name: &str) -> bool {
        self.shapes
            .iter()
            .any(|s| texts(std::slice::from_ref(s)).iter().any(|(text, at)| text == name && s.clip_rect.contains(at.center())))
    }
    fn drop(&mut self, at: Pos2) {
        self.run(button(at, false));
        (0..2).for_each(|_| self.run(vec![]));
    }
}

#[test]
fn a_move_is_what_is_shown_while_dragging() {
    for count in 1..6 {
        for from in 0..count {
            for to in 0..count {
                let (moved, mut all) = (Moved { from, to }, (0..count).collect::<Vec<_>>());
                moved.apply(&mut all);
                assert_eq!((0..count).map(|place| moved.before(place)).collect::<Vec<_>>(), all);
            }
        }
    }
    let mut all = [1, 2];
    Moved { from: 0, to: 2 }.apply(&mut all);
    Moved { from: 5, to: 0 }.apply(&mut all);
    Moved { from: 0, to: 0 }.apply::<u8>(&mut []);
    assert_eq!(all, [1, 2]);
}

#[test]
fn a_row_is_dragged_to_another_place() {
    let mut app = App::list(&["a", "b", "c", "d"]);
    let (a, c) = (app.at("a"), app.at("c"));
    app.all(drag(a, &[a + vec2(0.0, 10.0), c, c]));
    // The others make room at once, and nothing has moved until it is let go.
    assert!(app.at("b").y < c.y && app.at("c").y < c.y && (app.at("a").y - c.y).abs() < 1.0);
    assert!(app.moves.is_empty());
    app.drop(c);
    assert_eq!(app.names, ["b", "c", "a", "d"]);
    assert_eq!(app.moves, [Moved { from: 0, to: 2 }], "once");
    assert_eq!(app.chosen, "a");
    // Up again, and past the end.
    let (d, up) = (app.at("d"), pos2(a.x, -50.0));
    app.all(drag(d, &[d - vec2(0.0, 10.0), up, up]));
    app.drop(up);
    assert_eq!(app.names, ["d", "b", "c", "a"]);
}

#[test]
fn a_click_chooses_and_moves_nothing() {
    for mut app in [App::list(&["a", "b", "c"]), App::tabs(&["a", "b", "c"])] {
        let b = app.at("b");
        app.run(button(b, true));
        app.drop(b);
        assert!(app.chosen == "b" && app.moves.is_empty());
        // To where it was.
        let away = b + vec2(40.0, 40.0);
        app.all(drag(b, &[away, away, b, b]));
        app.drop(b);
        assert!(app.moves.is_empty());
    }
}

#[test]
fn escape_and_a_change_of_the_rows_let_go() {
    for mut app in [App::list(&["a", "b", "c"]), App::tabs(&["a", "b", "c"])] {
        let (a, c) = (app.at("a"), app.at("c"));
        app.all(drag(a, &[a + vec2(10.0, 10.0), c, c]));
        app.run(key(Key::Escape));
        app.run(vec![Event::PointerMoved(c + vec2(1.0, 0.0))]);
        app.drop(c);
        assert!(app.moves.is_empty());

        app.all(drag(a, &[a + vec2(10.0, 10.0), c, c]));
        app.names.remove(0);
        app.run(vec![]);
        app.drop(c);
        assert!(app.moves.is_empty(), "another one is there now");

        app.names = ["x", "y", "z"].map(String::from).into();
        (0..2).for_each(|_| app.run(vec![]));
        app.all(drag(a, &[a + vec2(10.0, 10.0), c, c]));
        app.names.truncate(1);
        app.run(vec![]);
        app.drop(c);
        assert!(app.moves.is_empty());
    }
}

#[test]
fn a_long_list_scrolls_while_a_row_is_dragged() {
    let names: Vec<String> = (0..200).map(|n| format!("n{n}")).collect();
    let mut app = App::list(&names.iter().map(String::as_str).collect::<Vec<_>>());
    let from = app.at("n1");
    let low = pos2(from.x, 200.0);
    app.all(drag(from, &[from + vec2(0.0, 10.0), low]));
    (0..200).for_each(|_| app.run(vec![]));
    assert!(!app.seen("n0") && app.seen("n1"));
    app.drop(low);
    let to = app.names.iter().position(|name| name == "n1").unwrap();
    assert!(to > 12, "{to}");
}

#[test]
fn alt_and_the_arrow_keys_move_what_has_the_keyboard() {
    let mut list = App::list(&["a", "b", "c"]);
    let a = list.at("a");
    list.run(button(a, true));
    list.drop(a);
    list.all(vec![alt(Key::ArrowDown), alt(Key::ArrowDown), alt(Key::ArrowDown)]);
    assert_eq!(list.names, ["b", "c", "a"]);
    list.run(alt(Key::ArrowUp));
    assert_eq!((list.names.join(""), list.chosen.as_str()), ("bac".into(), "a"));
    list.run(key(Key::ArrowDown));
    assert_eq!((list.names.join(""), list.chosen.as_str()), ("bac".into(), "c"), "without Alt they choose");

    let mut tabs = App::tabs(&["a", "b", "c"]);
    tabs.run(key(Key::Tab));
    tabs.run(vec![]);
    tabs.all(vec![alt(Key::ArrowRight), alt(Key::ArrowRight), alt(Key::ArrowRight), alt(Key::ArrowLeft)]);
    assert_eq!(tabs.names.join(""), "bac");
}

#[test]
fn tabs_of_any_width_are_dragged_without_flicker() {
    let mut app = App::tabs(&["i", "a much wider tab than that", "mm"]);
    let (i, wide) = (app.at("i"), app.at("a much wider tab than that"));
    app.all(drag(i, &[i + vec2(10.0, 0.0)]));
    let mut swaps = 0;
    let mut before = false;
    for x in 0..=((wide.x - i.x) as usize + 40) {
        app.run(vec![Event::PointerMoved(i + vec2(x as f32, 0.0))]);
        app.run(vec![]);
        let after = app.at("a much wider tab than that").x < wide.x - 5.0;
        swaps += usize::from(after != before);
        before = after;
    }
    assert_eq!(swaps, 1);
    app.drop(wide + vec2(40.0, 0.0));
    assert_eq!(app.names, ["a much wider tab than that", "i", "mm"]);
}

#[test]
fn tabs_on_several_lines_are_dragged_between_them() {
    let mut app = App::new(
        |ui, chosen, names, _, moved| {
            ui.set_max_width(150.0);
            Tabs::new(chosen, names, |name| name.clone()).reorder(moved).show(ui);
        },
        &["aaaa", "bbbb", "cccc", "dddd"],
    );
    let (a, d) = (app.at("aaaa"), app.at("dddd"));
    assert!(d.y > a.y + 10.0);
    let past = d + vec2(20.0, 0.0);
    app.all(drag(a, &[a + vec2(10.0, 0.0), past, past]));
    app.drop(past);
    assert_eq!(app.names, ["bbbb", "cccc", "dddd", "aaaa"]);
}

#[test]
fn a_tab_is_closed_with_its_cross_the_middle_button_or_delete() {
    let names = ["First", "Second", "Third"];
    let mut app = App::tabs(&names);
    // The cross is after the text.
    let text = find(&texts(&app.shapes), "Second").unwrap();
    let cross = pos2(text.right() + 12.0, text.center().y);
    app.run(button(cross, true));
    app.drop(cross);
    assert_eq!((app.closed.take(), app.chosen.as_str()), (Some(1), "First"), "without choosing it");
    assert_eq!(app.names.len(), 3, "that is for the app to do");

    let at = app.at("Third");
    for pressed in [true, false] {
        let press = Event::PointerButton { pos: at, button: PointerButton::Middle, pressed, modifiers: Modifiers::NONE };
        app.run(vec![Event::PointerMoved(at), press]);
    }
    assert_eq!((app.closed.take(), app.chosen.as_str()), (Some(2), "First"));

    let mut app = App::tabs(&names);
    app.run(key(Key::Delete));
    assert_eq!(app.closed, None, "none has the keyboard");
    app.run(key(Key::Tab));
    app.run(vec![]);
    app.run(key(Key::Delete));
    assert_eq!(app.closed, Some(0));
}

#[test]
fn a_mark_gives_way_to_the_cross_under_the_pointer() {
    let ctx = with(Theme::default());
    let (mut closed, mut circles) = (None, vec![]);
    let mut run = |events, close: bool| {
        let shapes = frame(&ctx, events, |ui| {
            let mut chosen = "One";
            let tabs = Tabs::new(&mut chosen, &["One", "Two"], |name| name.to_string()).mark(|name| *name == "Two");
            if close {
                tabs.close(&mut closed).show(ui)
            } else {
                tabs.show(ui)
            };
        });
        circles.push(shapes.iter().filter(|s| matches!(s.shape, Shape::Circle(_))).count());
        place(&shapes, "Two")
    };
    let two = run(vec![], true);
    run(vec![Event::PointerMoved(two)], true);
    run(vec![], true);
    run(vec![], false);
    run(vec![], false);
    assert_eq!((circles[0], circles[2], circles[4]), (1, 0, 1));
}

#[test]
fn tabs_scroll_on_one_line_to_the_one_that_is_chosen() {
    let names: Vec<String> = (0..30).map(|n| format!("Tab {n}")).collect();
    let mut app = App::tabs(&names.iter().map(String::as_str).collect::<Vec<_>>());
    let wait = |app: &mut App| (0..80).for_each(|_| app.run(vec![]));
    assert!(app.seen("Tab 0") && !app.seen("Tab 29"));
    assert_eq!(app.at("Tab 0").y, app.at("Tab 29").y);
    app.chosen = "Tab 29".into();
    wait(&mut app);
    assert!(app.seen("Tab 29") && !app.seen("Tab 0"));
    // It stays where the user scrolls to, with the arrow at the left end.
    let left = pos2(20.0, app.at("Tab 29").y);
    for _ in 0..10 {
        app.run(button(left, true));
        app.run(button(left, false));
        wait(&mut app);
    }
    assert!(app.seen("Tab 0") && !app.seen("Tab 29"));
    // The wheel needs no Shift.
    let wheel = Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        source: egui::MouseWheelSource::Wheel,
        delta: vec2(0.0, -300.0),
        modifiers: Modifiers::NONE,
        phase: egui::TouchPhase::Move,
    };
    app.run(vec![Event::PointerMoved(app.at("Tab 2")), wheel]);
    wait(&mut app);
    assert!(!app.seen("Tab 0"));
    // With room for all, there are no arrows and nothing scrolls.
    let few = App::tabs(&["a", "b"]);
    assert!(few.at("a").x < 40.0);
}

#[test]
fn a_tab_is_dragged_along_a_line_that_scrolls() {
    let names: Vec<String> = (0..30).map(|n| format!("Tab {n}")).collect();
    let mut app = App::tabs(&names.iter().map(String::as_str).collect::<Vec<_>>());
    let from = app.at("Tab 1");
    let end = pos2(590.0, from.y);
    app.all(drag(from, &[from + vec2(10.0, 0.0), end]));
    (0..200).for_each(|_| app.run(vec![]));
    app.drop(end);
    let to = app.names.iter().position(|name| name == "Tab 1").unwrap();
    assert!(to > 8, "{to}");
}

#[test]
fn nothing_is_drawn_once_all_tabs_are_closed() {
    for style in Style::ALL {
        let ctx = with(Theme::new(style, Palette::MONO_DARK));
        let draw = |tabs: bool| {
            let shapes = frame(&ctx, vec![], |ui| {
                if tabs {
                    Tabs::new(&mut 0, &[], |n| n.to_string()).close(&mut None).scroll().show(ui);
                }
            });
            shapes.iter().filter(|s| !matches!(s.shape, Shape::Noop)).count()
        };
        assert_eq!(draw(true), draw(false));
    }
}
