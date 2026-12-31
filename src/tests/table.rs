//! Tables.

use super::*;

/// A table of numbers, with what the user did in it.
struct Numbers {
    ctx: Context,
    sort: Option<Sort>,
    selected: Option<usize>,
    count: usize,
    drawn: Vec<usize>,
}

impl Numbers {
    fn new(count: usize) -> Self {
        let mut new = Self { ctx: with(Theme::default()), sort: None, selected: None, count, drawn: vec![] };
        (0..3).for_each(|_| _ = new.run(vec![]));
        new
    }
    fn run(&mut self, events: Vec<Event>) -> (TableResponse, Vec<ClippedShape>) {
        let Self { ctx, sort, selected, count, drawn } = self;
        let columns = [Column::new("Number"), Column::new("Double").width(100.0).right(), Column::new("Fixed").width(100.0).unsorted()];
        let mut out = TableResponse::default();
        let shapes = frame(ctx, events, |ui| {
            drawn.clear();
            out = Table::new(&columns).sort(sort).select(selected).height(300.0).show(ui, *count, |row| {
                drawn.push(row.index());
                row.text(row.index().to_string());
                row.text(format!("x{}", 2 * row.index()));
            });
        });
        (out, shapes)
    }
    fn click(&mut self, at: Pos2) -> TableResponse {
        self.run(button(at, true));
        self.run(button(at, false)).0
    }
    fn place(&mut self, text: &str) -> Pos2 {
        place(&self.run(vec![]).1, text)
    }
}

#[test]
fn a_table_draws_only_the_rows_that_are_seen_also_far_down_a_long_one() {
    let mut t = Numbers::new(5_000_000);
    assert!((5..12).contains(&t.drawn.len()), "{:?}", t.drawn);
    let at = t.place("0");
    t.click(at);
    t.run(key(Key::End));
    (0..120).for_each(|_| _ = t.run(vec![]));
    assert_eq!((t.selected, t.drawn.last()), (Some(4_999_999), Some(&4_999_999)));
    let shapes = t.run(vec![]).1;
    let y: Vec<f32> = t.drawn.iter().map(|i| place(&shapes, &i.to_string()).y).collect();
    assert!(y.windows(2).all(|y| (y[1] - y[0] - 36.0).abs() < 0.1), "evenly spaced: {y:?}");
}

#[test]
fn a_table_inside_something_that_scrolls_draws_no_more_than_is_seen() {
    let ctx = with(Theme::default());
    let mut drawn = 0;
    for _ in 0..4 {
        drawn = 0;
        frame(&ctx, vec![], |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| Table::new(&[Column::new("A")]).show(ui, 10_000, |_| drawn += 1));
        });
    }
    assert!((10..30).contains(&drawn), "{drawn}");
}

#[test]
fn headings_choose_an_order_and_turn_it_around() {
    let mut t = Numbers::new(5);
    let (number, fixed) = (t.place("Number"), t.place("Fixed"));
    assert!(t.click(number).sorted);
    assert_eq!(t.sort, Some(Sort { column: 0, descending: false }));
    assert!(t.click(number).sorted);
    assert_eq!(t.sort, Some(Sort { column: 0, descending: true }));
    assert!(!t.click(fixed).sorted, "a column left out");
    assert_eq!(t.sort.unwrap().order(1.cmp(&2)), std::cmp::Ordering::Greater);
}

#[test]
fn rows_are_selected_and_opened_with_the_pointer_and_the_keys() {
    let mut t = Numbers::new(100);
    let at = t.place("2");
    let r = t.click(at);
    assert_eq!((r.selected, r.opened, t.selected), (true, None, Some(2)));
    assert!(!t.click(at).selected, "already selected");
    for (k, to) in [(Key::ArrowDown, 3), (Key::ArrowUp, 2), (Key::Home, 0), (Key::ArrowUp, 0), (Key::PageDown, 7), (Key::End, 99)] {
        t.run(key(k));
        assert_eq!(t.selected, Some(to), "{k:?}");
    }
    (0..60).for_each(|_| _ = t.run(vec![]));
    assert!(t.drawn.contains(&99), "the selected row comes into view: {:?}", t.drawn);
    assert_eq!(t.run(key(Key::Enter)).0.opened, Some(99));
    // Fewer rows than before, such as after a filter.
    t.count = 3;
    t.run(vec![]);
    assert_eq!(t.run(key(Key::Enter)).0.opened, None);
    t.run(key(Key::ArrowDown));
    assert_eq!(t.selected, Some(0));
    t.count = 0;
    t.run(key(Key::ArrowDown));
}

#[test]
fn a_column_is_made_wider_by_its_edge_and_a_double_click_undoes_it() {
    let mut t = Numbers::new(3);
    let before = t.place("Double");
    // The first column ends where the second begins, 100 points before the third.
    let edge = pos2(t.place("Fixed").x, before.y);
    let starts = |t: &mut Numbers| texts(&t.run(vec![]).1).into_iter().find(|(s, _)| s == "Fixed").unwrap().1.left();
    let start = starts(&mut t);
    let edge = pos2(start - 12.0 - 100.0 - 3.0, edge.y);
    t.run(button(edge, true));
    t.run(vec![Event::PointerMoved(edge - vec2(50.0, 0.0))]);
    t.run(vec![Event::PointerMoved(edge - vec2(100.0, 0.0))]);
    t.run(button(edge - vec2(100.0, 0.0), false));
    let moved = start - starts(&mut t);
    assert!((95.0..105.0).contains(&moved), "{moved}");
    assert_eq!(t.sort, None, "dragging an edge does not sort");
    let edge = edge - vec2(100.0, 0.0);
    t.click(edge);
    t.click(edge);
    assert_eq!(starts(&mut t), start);
}

#[test]
fn a_field_in_a_cell_is_edited_and_keeps_the_keyboard_while_rows_scroll() {
    let ctx = with(Theme::default());
    let mut names = vec![String::new(); 50];
    let mut run = |events| {
        let (mut at, mut first) = (Pos2::ZERO, usize::MAX);
        frame(&ctx, events, |ui| {
            Table::new(&[Column::new("Name")]).height(300.0).show(ui, 50, |row| {
                let i = row.index();
                first = first.min(i);
                let r = row.cell(|ui| TextInput::new(&mut names[i]).show(ui));
                if i == 5 {
                    at = r.rect.center();
                }
            });
        });
        (at, first, names[5].clone())
    };
    run(vec![]);
    let at = run(vec![]).0;
    run(button(at, true));
    run(button(at, false));
    run(vec![Event::Text("ab".into())]);
    let wheel = Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, -80.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: Modifiers::NONE,
    };
    run(vec![wheel]);
    (0..30).for_each(|_| _ = run(vec![]));
    let (_, first, name) = run(vec![Event::Text("c".into())]);
    assert!((1..5).contains(&first), "scrolled: {first}");
    assert_eq!(name, "abc");
}

#[test]
fn odd_tables_do_not_stop_the_program() {
    let ctx = with(Theme::default());
    for _ in 0..3 {
        frame(&ctx, vec![], |ui| {
            Table::new(&[]).show(ui, 3, |row| row.text("no column for this"));
            Table::new(&[Column::new("Empty")]).empty("Nothing").select(&mut Some(9)).show(ui, 0, |_| unreachable!());
            let columns = [Column::new("a").width(f32::NAN), Column::new("b").width(-1.0), Column::new("c").width(f32::INFINITY)];
            Table::new(&columns).height(f32::NAN).show(ui, 2, |row| (0..5).for_each(|_| row.text("two\nlines ".repeat(50))));
            Table::new(&columns).id("small").height(-5.0).show(ui, 2, |row| row.text(""));
        });
    }
}

#[test]
fn a_menu_on_a_row_selects_it() {
    let ctx = with(Theme::default());
    let mut selected = None;
    let mut run = |events| {
        let (mut open, mut at) = (None, Pos2::ZERO);
        let shapes = frame(&ctx, events, |ui| {
            Table::new(&[Column::new("A")]).select(&mut selected).show(ui, 4, |row| {
                row.text(format!("row {}", row.index()));
                let i = row.index();
                row.menu(|ui| {
                    open = Some(i);
                    MenuItem::new("Item").show(ui);
                });
            });
        });
        if let Some((_, rect)) = texts(&shapes).into_iter().find(|(t, _)| t == "row 2") {
            at = rect.center();
        }
        (open, selected, at)
    };
    run(vec![]);
    let at = run(vec![]).2;
    let click = |pressed| {
        let button = Event::PointerButton { pos: at, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE };
        vec![Event::PointerMoved(at), button]
    };
    run(click(true));
    run(click(false));
    let (open, selected, _) = run(vec![]);
    assert_eq!((open, selected), (Some(2), Some(2)));
}

#[test]
fn tables_with_the_same_headings_stay_apart() {
    let ctx = with(Theme::default());
    let mut shapes = vec![];
    for _ in 0..3 {
        shapes = frame(&ctx, vec![], |ui| {
            ui.columns(2, |columns| {
                for ui in columns {
                    for style in [Style::PLAIN, Style::SOFT] {
                        Card::new("").style(style).show(ui, |ui| Table::new(&[Column::new("A")]).show(ui, 2, |row| row.text("text")));
                    }
                }
            });
        });
    }
    // egui writes this over components that it takes for one another.
    assert!(!texts(&shapes).iter().any(|(t, _)| t.contains("use of")), "{:?}", texts(&shapes));
}

#[test]
fn a_table_low_on_a_page_that_scrolls_has_the_height_it_needs() {
    let ctx = with(Theme::default());
    let mut heights = [0.0; 3];
    for _ in 0..4 {
        frame(&ctx, vec![], |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(780.0);
                let mut height = |table: Table<'_>, rows| ui.scope(|ui| _ = table.show(ui, rows, |_| ())).response.rect.height();
                let columns = [Column::new("A")];
                let table = || Table::new(&columns);
                heights = [height(table(), 5), height(table().height(300.0), 1000), height(table().height(300.0), 2)];
            });
        });
    }
    assert_eq!(heights, [6.0 * 36.0, 300.0, 3.0 * 36.0]);
}

/// Draws a table that is asked to show a row in the first frame only, and returns the rows that are seen once it has.
fn revealed(row: usize, count: usize, selects: bool) -> Vec<usize> {
    let (ctx, columns, mut drawn) = (with(Theme::default()), [Column::new("Number")], vec![]);
    let (mut ask, mut selected) = (Some(row), None);
    for i in 0..120 {
        frame(&ctx, vec![], |ui| {
            drawn.clear();
            let mut table = Table::new(&columns).height(300.0);
            if selects {
                table = table.select(&mut selected);
            }
            // Not at once, as a table is seldom new when something is found in it.
            table = table.reveal(if i == 2 { ask.take() } else { None });
            let _ = table.show(ui, count, |row| {
                drawn.push(row.index());
                row.text(row.index().to_string());
            });
        });
    }
    assert_eq!(selected, None, "showing a row does not select it");
    drawn
}

#[test]
fn a_table_scrolls_to_a_row_that_is_asked_for_and_no_further() {
    for selects in [false, true] {
        // The row after it may start right at the edge, where nothing of it shows.
        let seen = revealed(700, 1000, selects);
        assert!(seen.iter().rev().take(2).any(|row| *row == 700), "from above, it is the last that is seen: {seen:?}");
        assert_eq!(revealed(999, 1000, selects).last(), Some(&999));
        assert_eq!(revealed(2, 1000, selects).first(), Some(&0), "it was seen already");
        assert_eq!(revealed(1000, 1000, selects).first(), Some(&0), "there is no such row");
        assert_eq!(revealed(3, 0, selects), []);
    }
    let _ = Table::new(&[]).reveal(3);
}

#[test]
fn a_program_can_add_keys_to_a_table() {
    let mut t = Numbers::new(5);
    let id = t.run(vec![]).0.id.expect("its rows can be selected");
    t.ctx.memory_mut(|m| m.request_focus(id));
    t.run(vec![]);
    let mut pressed = 0;
    for events in [vec![], key(Key::ArrowRight), key(Key::ArrowDown), key(Key::ArrowRight)] {
        t.run(events);
        assert!(t.ctx.memory(|m| m.has_focus(id)), "the keyboard stays");
        t.ctx.memory_mut(|m| {
            m.set_focus_lock_filter(id, EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() })
        });
        pressed += t.ctx.input_mut(|i| i.count_and_consume_key(Modifiers::NONE, Key::ArrowRight));
    }
    assert_eq!((pressed, t.selected), (2, Some(0)), "its own keys go on working");

    let mut id = Some(id);
    frame(&t.ctx, vec![], |ui| id = Table::new(&[]).show(ui, 3, |_| ()).id);
    assert_eq!(id, None, "there is nothing for the keyboard to do");
}

#[test]
fn a_menu_and_a_field_stay_with_the_item_of_a_key() {
    // Whether rows have a key, and on which item the menu is and the text lands once a row came above it.
    for (keyed, stays) in [(true, 7), (false, 6)] {
        for secondary in [true, false] {
            let ctx = with(Theme::default());
            let mut names: Vec<(u32, String)> = (5..9).map(|key| (key, String::new())).collect();
            let run = |names: &mut Vec<(u32, String)>, events| {
                let (mut open, mut at) = (None, Pos2::ZERO);
                frame(&ctx, events, |ui| {
                    let keys: Vec<u32> = names.iter().map(|(key, _)| *key).collect();
                    let columns = [Column::new("Key"), Column::new("Name")];
                    let mut table = Table::new(&columns);
                    if keyed {
                        table = table.key(|row| keys[row]);
                    }
                    table.show(ui, keys.len(), |row| {
                        let (key, name) = &mut names[row.index()];
                        let key = *key;
                        row.text(key.to_string());
                        let field = row.cell(|ui| TextInput::new(name).show(ui)).rect;
                        if key == 7 {
                            at = if secondary { pos2(40.0, field.center().y) } else { field.center() };
                        }
                        row.menu(|ui| {
                            open = Some(key);
                            MenuItem::new("Item").show(ui);
                        });
                    });
                });
                (open, at)
            };
            run(&mut names, vec![]);
            let at = run(&mut names, vec![]).1;
            let which = if secondary { PointerButton::Secondary } else { PointerButton::Primary };
            for pressed in [true, false] {
                let click = Event::PointerButton { pos: at, button: which, pressed, modifiers: Modifiers::NONE };
                run(&mut names, vec![Event::PointerMoved(at), click]);
            }
            names.insert(0, (1, String::new()));
            let (open, _) = run(&mut names, vec![Event::Text("a".into())]);
            if secondary {
                assert_eq!(open, Some(stays), "keyed: {keyed}");
            } else {
                let typed: Vec<u32> = names.iter().filter(|(_, name)| name == "a").map(|(key, _)| *key).collect();
                assert_eq!(typed, [stays], "keyed: {keyed}");
            }
        }
    }
}
