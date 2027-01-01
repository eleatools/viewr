//! What others are chosen from, or stand in.

use super::*;

type Shown = (Rect, &'static str, Vec<(String, Rect)>);

fn held(key: Key, modifiers: Modifiers) -> Vec<Event> {
    let one = |pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers };
    vec![Event::PointerGone, one(true), one(false)]
}

/// One frame with these events, in which `modifiers` are held.
fn holding(ctx: &Context, modifiers: Modifiers, events: Vec<Event>, draw: impl FnMut(&mut Ui)) -> Vec<ClippedShape> {
    let screen = Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 800.0)));
    let mut all = vec![Event::ModifiersChanged(modifiers)];
    all.extend(events);
    let mut out = ctx.run_ui(RawInput { screen_rect: screen, events: all, ..Default::default() }, draw);
    out.textures_delta.clear();
    out.shapes
}

#[test]
fn a_list_is_picked_from_with_the_pointer_and_the_keys_and_draws_what_is_seen() {
    let ctx = with(Theme::default());
    let options: Vec<usize> = (0..10_000).collect();
    let (mut value, mut changes) = (0, 0);
    let mut run = |events| {
        let shapes = frame(&ctx, events, |ui| {
            egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                changes += u32::from(List::new(&mut value, &options, |n| format!("n{n}")).show(ui).changed());
            });
        });
        (value, texts(&shapes))
    };
    run(vec![]);
    let (_, shown) = run(vec![]);
    assert!((4..12).contains(&shown.len()), "{}", shown.len());
    let at = find(&shown, "n2").unwrap().center();
    run(button(at, true));
    run(button(at, false));
    run(key(Key::ArrowDown));
    assert_eq!(run(vec![]).0, 3);
    run(key(Key::End));
    (0..60).for_each(|_| _ = run(vec![]));
    let (value, shown) = run(vec![]);
    assert!(value == 9999 && find(&shown, "n9999").is_some());
    assert_eq!(changes, 3);
}

#[test]
fn a_dropdown_is_searched_by_typing_and_starts_afresh() {
    let ctx = with(Theme::default());
    let options = ["Amsterdam", "Berlin", "Élée", "Lisbon", "Lublin"];
    let mut value = "Berlin";
    let mut run = |events| {
        let mut rect = Rect::NOTHING;
        let shapes = frame(&ctx, events, |ui| {
            rect = Dropdown::new(&mut value, &options, |s| s.to_string()).search("Search").width(200.0).show(ui).rect;
        });
        (rect, value, texts(&shapes))
    };
    let at = run(vec![]).0.center();
    let open = |run: &mut dyn FnMut(Vec<Event>) -> Shown| {
        run(button(at, true));
        run(button(at, false));
        run(vec![]);
        run(vec![])
    };
    let (_, _, shown) = open(&mut run);
    assert!(find(&shown, "Lisbon").is_some());
    run(vec![Event::Text("LI".into())]);
    let (_, _, shown) = run(vec![]);
    assert!(find(&shown, "Lisbon").is_some() && find(&shown, "Lublin").is_some() && find(&shown, "Amsterdam").is_none(), "{shown:?}");
    // Berlin is the first that has it, then Lisbon.
    run(key(Key::ArrowDown));
    run(key(Key::Enter));
    let (_, now, shown) = run(vec![]);
    assert!(now == "Lisbon" && find(&shown, "Lublin").is_none(), "{now} {shown:?}");
    let (_, _, shown) = open(&mut run);
    assert!(find(&shown, "Amsterdam").is_some(), "what was typed is forgotten");
    let at = find(&shown, "Élée").unwrap().center();
    run(button(at, true));
    run(button(at, false));
    assert_eq!(run(vec![]).1, "Élée");
}

#[test]
fn a_dropdown_marks_what_was_typed_in_the_options_it_found() {
    let ctx = with(Theme::default());
    let options = ["Lisbon", "İstanbul is", "ÉLÉE", "New York"];
    let mut value = "Lisbon";
    let mut run = |events| {
        let mut rect = Rect::NOTHING;
        let shapes = frame(&ctx, events, |ui| {
            rect = Dropdown::new(&mut value, &options, |s| s.to_string()).search("Search").width(200.0).show(ui).rect;
        });
        (rect, marks(&shapes))
    };
    let at = run(vec![]).0.center();
    run(button(at, true));
    run(button(at, false));
    run(vec![]);
    assert_eq!(run(vec![]).1, [], "nothing was typed");
    let mut typed = |text: &str| {
        run(vec![Event::Key { key: Key::A, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::COMMAND }]);
        run(vec![Event::Text(text.into())]);
        run(vec![]).1
    };
    let marked = |text: &str, parts: &[&str]| (text.to_owned(), parts.iter().map(|p| p.to_string()).collect::<Vec<_>>());
    // The field with the chosen option has no marks, only the rows.
    assert_eq!(typed(" IS "), [marked("Lisbon", &["is"]), marked("İstanbul is", &["is"])]);
    assert_eq!(typed("élé"), [marked("ÉLÉE", &["ÉLÉ"])]);
    assert_eq!(typed("w y"), [marked("New York", &["w Y"])], "spaces count, as they do in the search");
    assert_eq!(typed("nowhere"), []);
}

#[test]
fn a_range_has_two_handles_that_do_not_pass_each_other() {
    let ctx = with(Theme::default());
    let (mut low, mut high) = (2, 8);
    let mut run = |events, set: Option<(i32, i32)>| {
        (low, high) = set.unwrap_or((low, high));
        let mut rect = Rect::NOTHING;
        frame(&ctx, events, |ui| rect = RangeSlider::new(&mut low, &mut high, 0..=10).width(216.0).show(ui).rect);
        (rect, (low, high))
    };
    let (rect, _) = run(vec![], None);
    let grip = Theme::default().size(|s| s.handle);
    let at = |n: f32| pos2(rect.left() + grip / 2.0 + n / 10.0 * (216.0 - grip), rect.center().y);
    let move_to = |n| vec![Event::PointerMoved(at(n))];
    let mut drag = |set, from: f32, to: f32| {
        run(vec![], Some(set));
        run(button(at(from), true), None);
        run(move_to(to), None);
        let out = run(button(at(to), false), None).1;
        run(vec![Event::PointerGone], None);
        out
    };
    assert_eq!(drag((2, 8), 2.0, 4.0), (4, 8));
    assert_eq!(drag((2, 8), 7.0, 6.0), (2, 6), "the nearest");
    assert_eq!(drag((2, 5), 2.0, 9.0), (5, 5), "it stops at the other");
    assert_eq!(drag((0, 0), 0.0, 3.0), (0, 3), "from the same place, to either side");
    assert_eq!(drag((10, 10), 10.0, 7.0), (7, 10));
    run(vec![], Some((3, 4)));
    let mut press = |k| {
        run(key(k), None);
        run(vec![], None).1
    };
    press(Key::Tab);
    press(Key::ArrowRight);
    assert_eq!(press(Key::ArrowRight), (4, 4));
    press(Key::Tab);
    assert_eq!(press(Key::ArrowRight), (4, 5));
}

#[test]
fn several_rows_are_selected_as_in_a_list_of_files() {
    let ctx = with(Theme::default());
    let mut rows = std::collections::BTreeSet::new();
    let mut opened = None;
    let mut run = |modifiers, events| {
        let shapes = holding(&ctx, modifiers, events, |ui| {
            let table = Table::new(&[Column::new("Row")]).select_many(&mut rows).show(ui, 20, |row| {
                row.text(format!("r{}", row.index()));
                row.menu(|_| ());
            });
            opened = table.opened.or(opened);
        });
        (rows.iter().copied().collect::<Vec<_>>(), texts(&shapes))
    };
    run(Modifiers::NONE, vec![]);
    let (_, shown) = run(Modifiers::NONE, vec![]);
    let mut click = |modifiers, row: usize, which| {
        let at = find(&shown, &format!("r{row}")).unwrap().center();
        for pressed in [true, false] {
            run(modifiers, vec![Event::PointerMoved(at), Event::PointerButton { pos: at, button: which, pressed, modifiers }]);
        }
        run(Modifiers::NONE, vec![]).0
    };
    let first = PointerButton::Primary;
    assert_eq!(click(Modifiers::NONE, 2, first), [2]);
    assert_eq!(click(Modifiers::SHIFT, 5, first), [2, 3, 4, 5]);
    assert_eq!(click(Modifiers::SHIFT, 1, first), [1, 2], "from where it started");
    assert_eq!(click(Modifiers::COMMAND, 7, first), [1, 2, 7]);
    assert_eq!(click(Modifiers::COMMAND, 1, first), [2, 7]);
    assert_eq!(click(Modifiers::NONE, 7, PointerButton::Secondary), [2, 7], "a menu for all of them");
    run(Modifiers::NONE, key(Key::Escape));
    run(Modifiers::NONE, key(Key::Tab));
    let mut press = |k, modifiers| {
        run(modifiers, held(k, modifiers));
        run(Modifiers::NONE, vec![]).0
    };
    press(Key::ArrowDown, Modifiers::NONE);
    let from = press(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(from.len(), 1);
    assert_eq!(press(Key::ArrowDown, Modifiers::SHIFT), [from[0], from[0] + 1]);
    press(Key::ArrowUp, Modifiers::SHIFT);
    assert_eq!(press(Key::ArrowUp, Modifiers::SHIFT), [from[0] - 1, from[0]]);
    assert_eq!(press(Key::A, Modifiers::COMMAND).len(), 20);
    press(Key::Home, Modifiers::NONE);
    assert_eq!(press(Key::Enter, Modifiers::NONE), [0]);
    assert_eq!(opened, Some(0));
}

#[test]
fn a_selection_of_several_survives_what_the_app_does_to_it() {
    let ctx = with(Theme::default());
    let mut rows: std::collections::BTreeSet<usize> = [3, 900, usize::MAX].into();
    for count in [0, 1, 1000, 5, 0] {
        for events in [vec![], key(Key::Tab), key(Key::ArrowDown), held(Key::ArrowUp, Modifiers::SHIFT), key(Key::Enter)] {
            frame(&ctx, events, |ui| _ = Table::new(&[Column::new("Row")]).select_many(&mut rows).show(ui, count, |row| row.text("x")));
        }
        rows.insert(count + 1);
    }
}

#[test]
fn a_section_folds_and_an_app_can_keep_whether_it_is_open() {
    let ctx = with(Theme::default());
    let mut own = false;
    let mut run = |events| {
        let mut inside = [false; 2];
        let shapes = frame(&ctx, events, |ui| {
            inside[0] = Collapsible::new("First").starts_open().show(ui, |ui| ui.label("inside")).is_some();
            inside[1] = Collapsible::new("Second").open(&mut own).show(ui, |ui| ui.label("inside too")).is_some();
        });
        (inside, texts(&shapes))
    };
    (0..30).for_each(|_| _ = run(vec![]));
    let (inside, shown) = run(vec![]);
    assert_eq!(inside, [true, false]);
    for title in ["Second", "First"] {
        let at = find(&shown, title).unwrap().center();
        run(button(at, true));
        run(button(at, false));
    }
    (0..60).for_each(|_| _ = run(vec![]));
    assert_eq!(run(vec![]).0, [false, true]);
    run(key(Key::Tab));
    run(key(Key::Enter));
    (0..60).for_each(|_| _ = run(vec![]));
    assert_eq!(run(vec![]).0, [true, true], "with the keyboard");
    assert!(own);
}

#[test]
fn a_popover_stays_while_it_is_used_and_closes_from_outside() {
    let ctx = with(Theme::default());
    let mut value = 1;
    let mut run = |events| {
        let mut open = false;
        let shapes = frame(&ctx, events, |ui| {
            let r = Button::new("View").show(ui);
            open = popover(ui, &r, |ui| {
                ui.label("inside");
                Dropdown::new(&mut value, &[1, 2], |n| format!("option {n}")).show(ui);
            })
            .is_some();
        });
        (open, value, texts(&shapes))
    };
    run(vec![]);
    let view = find(&run(vec![]).2, "View").unwrap().center();
    // Clicks here, or else presses Escape.
    let mut after = |at: Option<Pos2>| {
        for events in at.map_or(vec![key(Key::Escape)], |at| vec![button(at, true), button(at, false)]) {
            run(events);
        }
        run(vec![]);
        run(vec![])
    };
    let mut click = |at| after(Some(at));
    assert!(click(view).0);
    assert!(!click(view).0, "the same button closes it");
    let (_, _, shown) = click(view);
    assert!(click(find(&shown, "inside").unwrap().center()).0);
    let (_, _, shown) = click(find(&shown, "option 1").unwrap().center());
    let (open, value, _) = click(find(&shown, "option 2").unwrap().center());
    assert!(open && value == 2, "a list in it closes alone");
    let (_, _, shown) = click(view);
    assert!(find(&shown, "inside").is_none());
    let (_, _, shown) = click(view);
    click(find(&shown, "option 2").unwrap().center());
    assert!(after(None).0, "Escape is for the list first");
    assert!(!after(None).0);
    assert!(after(Some(view)).0);
    assert!(!after(Some(pos2(500.0, 700.0))).0);
}

#[test]
fn the_edge_of_a_split_is_dragged_and_put_back() {
    let ctx = with(Theme::default());
    let mut time = 0.0;
    let mut run = |events| {
        time += 0.05;
        let mut panes = [Rect::NOTHING; 2];
        let screen = Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 800.0)));
        let mut out = ctx.run_ui(RawInput { screen_rect: screen, time: Some(time), events, ..Default::default() }, |ui| {
            Split::columns("split").share(0.25).height(200.0).fixed().show(ui, |split| {
                panes[0] = split.pane(|ui| ui.max_rect());
                panes[1] = split.pane(|ui| ui.max_rect());
            });
        });
        out.textures_delta.clear();
        panes
    };
    let before = run(vec![]);
    let room = before[0].width() + before[1].width();
    assert!((before[0].width() / room - 0.25).abs() < 0.01 && before[0].height() == 200.0, "{before:?}");
    let edge = pos2((before[0].right() + before[1].left()) / 2.0, 100.0);
    run(button(edge, true));
    run(vec![Event::PointerMoved(edge + vec2(100.0, 0.0))]);
    run(vec![]);
    run(button(edge + vec2(100.0, 0.0), false));
    let after = run(vec![]);
    assert!((after[0].width() - before[0].width() - 100.0).abs() < 1.5, "{after:?}");
    run(button(pos2(300.0, 700.0), true));
    run(button(pos2(300.0, 700.0), false));
    (0..20).for_each(|_| _ = run(vec![]));
    for pressed in [true, false, true, false] {
        run(button(edge + vec2(100.0, 0.0), pressed));
    }
    run(vec![Event::PointerGone]);
    assert_eq!(run(vec![]), before, "a double-click puts it back");
    run(key(Key::Tab));
    run(vec![]);
    run(key(Key::ArrowRight));
    run(vec![]);
    assert!(run(vec![])[0].width() > before[0].width() + 10.0);
}

#[test]
fn a_pattern_is_as_wide_as_the_page_and_never_too_much() {
    for (pattern, spacing) in [(Pattern::Grid, 24.0), (Pattern::Dots, 24.0), (Pattern::Dots, 0.001), (Pattern::Grid, 0.001)] {
        let ctx = with(Theme::default().sizes(|s| s.pattern = spacing));
        let mut shapes = vec![];
        for _ in 0..2 {
            let screen = Some(Rect::from_min_size(Pos2::ZERO, vec2(6000.0, 4000.0)));
            let input = RawInput { screen_rect: screen, ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| _ = Page::new().pattern(pattern).show(ui, |ui| ui.label("Page")));
            out.textures_delta.clear();
            shapes = out.shapes;
        }
        let mesh = shapes.iter().find_map(|s| if let Shape::Mesh(m) = &s.shape { Some(m.clone()) } else { None }).unwrap();
        assert!(mesh.calc_bounds().width() > 5900.0 && mesh.vertices.len() <= 4 * 21_000, "{}", mesh.vertices.len());
    }
}

/// What a screen reader is told in the frame after these.
fn told(ctx: &Context, frames: Vec<Vec<Event>>, mut draw: impl FnMut(&mut Ui)) -> egui::accesskit::TreeUpdate {
    ctx.enable_accesskit();
    let mut update = None;
    for events in frames.into_iter().chain([vec![], vec![]]) {
        let screen = Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 800.0)));
        let mut out = ctx.run_ui(RawInput { screen_rect: screen, events, ..Default::default() }, &mut draw);
        out.textures_delta.clear();
        update = out.platform_output.accesskit_update;
    }
    update.unwrap()
}

/// The names of everything, and that of what the keyboard is on.
fn read_aloud(ctx: &Context, frames: Vec<Vec<Event>>, draw: impl FnMut(&mut Ui)) -> (Vec<String>, Option<String>) {
    let update = told(ctx, frames, draw);
    let find = |id| update.nodes.iter().find(|(other, _)| *other == id).map(|(_, node)| node);
    let focus = find(update.focus);
    let current = focus.and_then(|node| node.active_descendant()).map(|id| find(id).expect("a row that is there")).or(focus);
    let name = |node: &egui::accesskit::Node| node.label().map(str::to_owned);
    (update.nodes.iter().filter_map(|(_, node)| name(node)).collect(), current.and_then(name))
}

#[test]
fn a_screen_reader_is_told_what_a_dot_means() {
    let update = told(&with(Theme::default()), vec![], |ui| {
        StatusDot::new(Status::Ok).text("Connected").tooltip("Since Monday").show(ui);
        StatusDot::new(None).tooltip("Offline").show(ui);
    });
    // The words of a label are its value.
    let words: Vec<&str> = update.nodes.iter().filter_map(|(_, node)| node.value()).collect();
    assert!(words.contains(&"Connected") && words.contains(&"Offline"), "{words:?}");
}

#[test]
fn a_screen_reader_is_told_the_row_the_keyboard_is_on() {
    let down = || vec![key(Key::Tab), vec![], key(Key::ArrowDown)];
    let mut value = 1;
    let (_, now) = read_aloud(&with(Theme::default()), down(), |ui| _ = List::new(&mut value, &[1, 2], |n| format!("n{n}")).show(ui));
    assert_eq!(now.as_deref(), Some("n2"));

    fn cells(row: &mut TableRow<'_>) {
        row.text(format!("r{}", row.index()));
        row.text("size");
    }
    let columns = [Column::new("Name"), Column::new("Size")];
    let (mut one, mut many) = (Some(1), [1].into());
    let (_, now) = read_aloud(&with(Theme::default()), down(), |ui| _ = Table::new(&columns).select(&mut one).show(ui, 9, cells));
    assert_eq!(now.as_deref(), Some("r2, size"));
    let (_, now) = read_aloud(&with(Theme::default()), down(), |ui| _ = Table::new(&columns).select_many(&mut many).show(ui, 9, cells));
    assert_eq!(now.as_deref(), Some("r2, size"));

    let open = vec![key(Key::Tab), vec![], key(Key::Enter), vec![], vec![], key(Key::ArrowDown)];
    let (_, now) = read_aloud(&with(Theme::default()), open, |ui| {
        Dropdown::new(&mut value, &[1, 2, 3], |n| format!("n{n}")).search("Search").show(ui);
    });
    assert_eq!(now.as_deref(), Some("n3"));
}

#[test]
fn a_row_can_be_given_a_name_for_a_screen_reader() {
    let columns = [Column::new("Name"), Column::new("Size")];
    // What the row with the keyboard is called, and the one below it.
    let names = |cells: fn(&mut TableRow<'_>)| {
        let mut selected = Some(1);
        let down = vec![key(Key::Tab), vec![], key(Key::ArrowDown)];
        let update = told(&with(Theme::default()), down, |ui| _ = Table::new(&columns).select(&mut selected).show(ui, 4, cells));
        let rows = update.nodes.iter().filter(|(_, node)| node.role() == egui::accesskit::Role::Row);
        let names: Vec<_> = rows.map(|(_, node)| node.label().unwrap_or_default().to_owned()).collect();
        assert_eq!(names.len(), 4);
        (names[2].clone(), names[3].clone())
    };
    let both = |now: &str, below: &str| (now.to_owned(), below.to_owned());
    fn cell(row: &mut TableRow<'_>) {
        let name = format!("r{}", row.index());
        row.cell(|ui| Highlight::new(name, [0..1]).truncate().show(ui));
    }
    fn name(row: &mut TableRow<'_>) {
        row.name(format!("r{}", row.index()));
    }

    let unnamed = names(|row| {
        cell(row);
        row.text("size");
    });
    assert_eq!(unnamed, both("size", "size"), "without a name");
    let named = names(|row| {
        name(row);
        cell(row);
        row.text("size");
    });
    assert_eq!(named, both("r2, size", "r3"));
    let after = names(|row| {
        cell(row);
        row.text("size");
        row.name("another");
        name(row);
    });
    assert_eq!(after, named, "in any order, and the last name counts");
    let cells_only = names(|row| {
        name(row);
        cell(row);
    });
    assert_eq!(cells_only, both("r2", "r3"));
    assert_eq!(names(|row| row.name("")), both("", ""));
}

#[test]
fn a_screen_reader_is_told_which_row_it_is_of_how_many() {
    let events = || vec![key(Key::Tab), vec![], key(Key::ArrowDown)];
    let place = |update: egui::accesskit::TreeUpdate| {
        let find = |id| update.nodes.iter().find(|(other, _)| *other == id).map(|(_, node)| node).unwrap();
        let row = find(update.focus).active_descendant().unwrap();
        // The number of rows is that of the nearest around the row that has one.
        let mut around = row;
        let count = loop {
            around = update.nodes.iter().find(|(_, node)| node.children().contains(&around)).expect("it is in something").0;
            if let Some(count) = find(around).size_of_set() {
                break count;
            }
        };
        (find(row).position_in_set(), count)
    };
    let (mut value, mut one) = (1, Some(1));
    let options: Vec<usize> = (0..20).collect();
    let update = told(&with(Theme::default()), events(), |ui| _ = List::new(&mut value, &options, |n| n.to_string()).show(ui));
    assert_eq!(place(update), (Some(2), 20));
    let update = told(&with(Theme::default()), events(), |ui| {
        Table::new(&[Column::new("Row")]).select(&mut one).show(ui, 1_000_000, |row| row.text("Text"));
    });
    assert_eq!(place(update), (Some(2), 1_000_000));
    let open = vec![key(Key::Tab), vec![], key(Key::Enter), vec![], vec![], key(Key::ArrowDown)];
    let update = told(&with(Theme::default()), open, |ui| {
        Dropdown::new(&mut value, &options, |n| n.to_string()).search("Search").show(ui);
    });
    assert_eq!(place(update), (Some(3), 20));
}

#[test]
fn sliders_and_small_buttons_have_names() {
    let (mut low, mut high, mut open, mut city) = (1, 5, true, 1);
    let (names, _) = read_aloud(&with(Theme::default()), vec![], |ui| {
        Slider::new(&mut low, 0..=9).name("Volume").show(ui);
        FormField::new("Price").show(ui, |ui| RangeSlider::new(&mut low, &mut high, 0..=9).names("From", "To").show(ui));
        FormField::new("Age").show(ui, |ui| RangeSlider::new(&mut low, &mut high, 0..=9).show(ui));
        FormField::new("City").show(ui, |ui| Dropdown::new(&mut city, &[1], |_| "Lisbon".into()).show(ui));
        NumberInput::new(&mut low).show(ui);
        NumberInput::new(&mut high).button_names("Moins", "Plus").show(ui);
        Banner::new(Status::Info, "Message").open(&mut open).show(ui);
    });
    for name in ["Volume", "Price, From", "Price, To", "City, Lisbon", "Less", "More", "Moins", "Plus", "Close"] {
        assert_eq!(names.iter().filter(|n| *n == name).count(), 1, "{name}: {names:?}");
    }
    assert_eq!(names.iter().filter(|n| *n == "Age").count(), 2);
    assert!(!names.iter().any(|n| ["×", "+", "−"].contains(&n.as_str())));
}

#[test]
fn a_screen_reader_is_told_what_is_wrong_in_a_field_or_its_help() {
    let mut text = String::new();
    let update = told(&with(Theme::default()), vec![], |ui| {
        let wrong = Some("A name is needed");
        FormField::new("Name").help("Help").error(wrong).show(ui, |ui| TextInput::new(&mut text).show(ui));
        FormField::new("E-mail").help("For receipts").show(ui, |ui| TextInput::new(&mut text).show(ui));
        FormField::new("Price").error(Some("Too low")).show(ui, |ui| RangeSlider::new(&mut 1, &mut 2, 0..=9).show(ui));
        TextInput::new(&mut text).error(Some("Alone")).show(ui);
    });
    let notes = |note: &str| {
        let found = update.nodes.iter().filter(|(_, node)| node.description() == Some(note));
        found.map(|(_, node)| node.invalid().is_some()).collect::<Vec<_>>()
    };
    assert_eq!(notes("A name is needed"), [true]);
    assert_eq!(notes("For receipts"), [false]);
    assert_eq!(notes("Too low"), [true, true], "both handles");
    assert_eq!(notes("Alone"), [true]);
}

#[test]
fn a_screen_reader_says_numbers_without_the_digits_of_how_they_are_stored() {
    let (mut part, mut step, mut low, mut high, mut weight) = (0.65_f32, 0.25_f32, 0.1_f32, 0.7_f32, -2.3_f32);
    let (mut tiny, mut whole) = (0.000_012_f64, 7);
    let update = told(&with(Theme::default()), vec![], |ui| {
        Slider::new(&mut part, 0.0..=1.0).show(ui);
        Slider::new(&mut step, 0.0..=1.0).step(0.25).show(ui);
        RangeSlider::new(&mut low, &mut high, 0.0..=1.0).show(ui);
        Slider::new(&mut tiny, 0.0..=0.0001).show(ui);
        Slider::new(&mut whole, 0..=1000).show(ui);
        NumberInput::new(&mut weight).show(ui);
    });
    let mut said: Vec<f64> = update.nodes.iter().filter_map(|(_, node)| node.numeric_value()).collect();
    said.sort_by(f64::total_cmp);
    assert_eq!(said, [-2.3, 0.000_012, 0.1, 0.25, 0.65, 0.7, 7.0]);
    assert_eq!(part, 0.65, "the value itself is left as it is");
}
