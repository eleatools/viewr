//! Lists, menus and tooltips.

use super::*;

#[test]
fn a_list_has_the_theme_of_its_section_and_chooses() {
    let ctx = with(Theme::new(Style::PLAIN, Palette::MONO_DARK));
    let mut value = "one";
    let mut run = |events| {
        let (mut rect, mut changed) = (Rect::NOTHING, false);
        let shapes = frame(&ctx, events, |ui| {
            theme_scope(
                ui,
                |t| t.style(Style::TECHNICAL),
                |ui| {
                    let r = Dropdown::new(&mut value, &["one", "two"], |s| s.to_string()).width(200.0).show(ui);
                    (rect, changed) = (r.rect, r.changed());
                },
            )
        });
        (cuts(&shapes), rect, changed)
    };
    let (closed, rect, _) = run(vec![]);
    run(button(rect.center(), true));
    run(button(rect.center(), false));
    run(vec![]);
    let (open, ..) = run(vec![]);
    assert_eq!(closed, 0, "a closed field is a line in this style");
    assert!(open >= 2, "the list and its chosen row: {open}");
    let row = Style::TECHNICAL.height;
    let second = pos2(rect.center().x, rect.bottom() + 4.0 + 6.0 + row + 2.0 + row / 2.0);
    run(button(second, true));
    assert!(run(button(second, false)).2, "the choice is reported");
    assert_eq!(value, "two");
}

#[test]
fn a_menu_has_the_theme_of_its_section_and_closes_when_an_item_is_chosen() {
    let ctx = with(Theme::new(Style::PLAIN, Palette::MONO_DARK));
    let mut chosen = 0;
    let mut run = |events| {
        let (mut item, mut start) = (None, Pos2::ZERO);
        frame(&ctx, events, |ui| {
            theme_scope(
                ui,
                |t| t.style(Style::TECHNICAL),
                |ui| {
                    start = ui.cursor().min;
                    item = Menu::new("File").show(ui, |ui| {
                        assert_eq!(theme(ui).style, Style::TECHNICAL);
                        let short = MenuItem::new("Open").show(ui);
                        let long = MenuItem::new("A much longer name than the menu is wide").shortcut("Ctrl+Shift+O").show(ui);
                        chosen += u32::from(short.clicked());
                        (short.rect, long.rect)
                    });
                },
            )
        });
        (item, start + vec2(20.0, 10.0))
    };
    let (closed, at) = run(vec![]);
    assert!(closed.is_none());
    run(button(at, true));
    run(button(at, false));
    run(vec![]);
    let (short, long) = run(vec![]).0.expect("open");
    assert!(long.width() > 200.0);
    assert_eq!(short.width(), long.width(), "every item is as wide as the widest");
    run(button(short.center(), true));
    run(button(short.center(), false));
    assert!(run(vec![]).0.is_none(), "closed");
    assert_eq!(chosen, 1);
}

#[test]
fn a_tooltip_has_the_theme_of_its_component_also_when_that_is_off() {
    for enabled in [true, false] {
        let ctx = with(Theme::new(Style::PLAIN, Palette::MONO_DARK));
        let mut cut = Vec::new();
        for i in 0..6 {
            let events = if i == 1 { vec![Event::PointerMoved(pos2(20.0, 15.0))] } else { vec![] };
            let input = RawInput { time: Some(f64::from(i)), events, ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| {
                ui.add_enabled(enabled, Button::new("A wide button").style(Style::TECHNICAL).tooltip("Why"));
            });
            out.textures_delta.clear();
            cut.push(cuts(&out.shapes));
        }
        assert_eq!((cut[0], cut[5]), (1, 2), "enabled: {enabled}, {cut:?}");
    }
}

#[test]
fn in_a_bar_an_open_menu_gives_way_to_the_one_under_the_pointer() {
    let ctx = with(Theme::default());
    let run = |events| {
        let (mut open, mut places) = ([false; 2], [Pos2::ZERO; 2]);
        frame(&ctx, events, |ui| {
            MenuBar::new().show(ui, |ui| {
                for i in 0..2 {
                    places[i] = ui.cursor().min + vec2(15.0, 0.0);
                    open[i] = Menu::new("Menu").show(ui, |ui| MenuItem::new("Item").show(ui)).is_some();
                }
            });
        });
        (open, places)
    };
    let places = run(vec![]).1.map(|p| p + vec2(0.0, 12.0));
    run(vec![Event::PointerMoved(places[1])]);
    assert_eq!(run(vec![]).0, [false, false], "nothing opens before a click");
    run(button(places[0], true));
    run(button(places[0], false));
    assert_eq!(run(vec![]).0, [true, false]);
    run(vec![Event::PointerMoved(places[1])]);
    run(vec![]);
    assert_eq!(run(vec![]).0, [false, true]);
}

#[test]
fn a_menu_in_a_menu_opens_beside_it_in_the_same_theme_and_closes_with_it() {
    let ctx = with(Theme::new(Style::PLAIN, Palette::MONO_DARK));
    let mut chosen = 0;
    let mut run = |events| {
        let (mut row, mut item) = (None, None);
        frame(&ctx, events, |ui| {
            theme_scope(
                ui,
                |t| t.style(Style::TECHNICAL),
                |ui| {
                    Menu::new("Outer").show(ui, |ui| {
                        let top = ui.cursor().min;
                        item = Menu::new("Inner").show(ui, |ui| {
                            assert_eq!(theme(ui).style, Style::TECHNICAL);
                            let r = MenuItem::new("Item").checked(true).show(ui);
                            chosen += u32::from(r.clicked());
                            r.rect
                        });
                        row = Some(Rect::from_min_size(top, vec2(150.0, Style::TECHNICAL.height)));
                    });
                },
            );
        });
        (row, item)
    };
    let at = pos2(25.0, 18.0);
    run(vec![]);
    run(button(at, true));
    run(button(at, false));
    run(vec![]);
    let (row, item) = run(vec![]);
    let row = row.expect("the outer menu is open");
    assert!(item.is_none());
    run(vec![Event::PointerMoved(row.center())]);
    run(vec![]);
    let item = run(vec![]).1.expect("the inner menu is open");
    assert!(item.left() > row.right(), "beside: {item} {row}");
    run(vec![Event::PointerMoved(item.center())]);
    run(button(item.center(), true));
    run(button(item.center(), false));
    run(vec![]);
    let (row, item) = run(vec![]);
    assert!(row.is_none() && item.is_none(), "both closed");
    assert_eq!(chosen, 1);
}

#[test]
fn a_context_menu_opens_with_the_secondary_button_only() {
    let ctx = with(Theme::default());
    let run = |which, pressed| {
        let mut open = false;
        let at = pos2(15.0, 12.0);
        let events = vec![Event::PointerMoved(at), Event::PointerButton { pos: at, button: which, pressed, modifiers: Modifiers::NONE }];
        frame(&ctx, events, |ui| {
            let r = Button::new("Something").show(ui);
            open = Menu::context(ui, &r, |ui| MenuItem::new("Item").show(ui)).is_some();
        });
        open
    };
    run(PointerButton::Primary, true);
    assert!(!run(PointerButton::Primary, false));
    run(PointerButton::Secondary, true);
    assert!(run(PointerButton::Secondary, false));
}

#[test]
fn a_long_list_keeps_its_width() {
    let ctx = with(Theme::default());
    let (mut n, items) = (0, (0..60).collect::<Vec<_>>());
    let mut run = |events| {
        let mut at = Pos2::ZERO;
        let shapes =
            frame(&ctx, events, |ui| at = Dropdown::new(&mut n, &items, |n| format!("Row {n}")).width(200.0).show(ui).rect.center());
        let right = shapes.iter().map(|s| s.shape.visual_bounding_rect()).filter(|r| r.is_finite()).map(|r| r.right()).fold(0.0, f32::max);
        (at, right)
    };
    let at = run(vec![]).0;
    run(button(at, true));
    run(button(at, false));
    let widths: Vec<f32> = (0..40).map(|_| run(vec![]).1).collect();
    assert_eq!(widths[10], widths[39]);
    assert!(widths[39] < 260.0, "{}", widths[39]);
}

#[test]
fn a_list_marks_the_parts_its_app_gives_also_in_a_row_that_is_dragged() {
    let ctx = with(Theme::default());
    let mut value = "Inbox";
    let mut moved = None;
    let mut run = |events| {
        let mut rect = Rect::NOTHING;
        let shapes = frame(&ctx, events, |ui| {
            let list = List::new(&mut value, &["Inbox", "Sent", "été 👍"], |s| s.to_string()).width(200.0).reorder(&mut moved);
            // Parts that are not in the text, or start inside a character, are the app's mistake but no reason to stop.
            let parts = |s: &&str| if s.starts_with('I') { vec![2..5, 0..1] } else { s.find('é').map_or(vec![], |_| vec![1..2, 90..99]) };
            rect = list.highlight(parts).show(ui).rect;
        });
        (rect, marks(&shapes))
    };
    let expected = [("Inbox".into(), vec!["I".into(), "box".into()]), ("été 👍".into(), vec!["é".into()])];
    let (rect, marks) = run(vec![]);
    assert_eq!(marks, expected);
    let first = pos2(rect.center().x, rect.top() + 5.0);
    run(button(first, true));
    run(vec![Event::PointerMoved(first + vec2(0.0, 40.0))]);
    let (_, mut marks) = run(vec![]);
    marks.sort();
    assert_eq!(marks, expected);
}
