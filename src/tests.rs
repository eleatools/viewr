//! Checks across themes and components, drawn without a window.

use crate::{theme::contrast, widgets::button_colors, *};
use egui::{Color32, Context, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, Ui, epaint::ClippedShape, pos2, vec2};

fn frame(ctx: &Context, events: Vec<Event>, draw: impl FnMut(&mut Ui)) -> Vec<ClippedShape> {
    let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 800.0))), events, ..Default::default() };
    let mut out = ctx.run_ui(input, draw);
    out.textures_delta.clear();
    out.shapes
}

fn with(theme: Theme) -> Context {
    let ctx = Context::default();
    install(&ctx, theme);
    ctx
}

fn button(at: Pos2, pressed: bool) -> Vec<Event> {
    vec![Event::PointerMoved(at), Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }]
}

fn key(key: Key) -> Vec<Event> {
    vec![Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }]
}

/// How many shapes with cut corners were drawn, which only the technical style has.
fn cuts(shapes: &[ClippedShape]) -> usize {
    fn walk(s: &Shape) -> usize {
        match s {
            Shape::Vec(v) => v.iter().map(walk).sum(),
            Shape::Path(p) if p.closed => 1,
            _ => 0,
        }
    }
    shapes.iter().map(|s| walk(&s.shape)).sum()
}

/// One of every component.
fn everything(ui: &mut Ui) {
    let (mut text, mut on, mut n, mut choice) = (String::from("text"), true, 3, 2);
    TitleBar::new("Title").show(ui, |ui| Menu::new("Bar").show(ui, |_| ()));
    MenuBar::new().docked().show(ui, |ui| Menu::new("Docked").show(ui, |_| ()));
    StatusBar::new().show(ui, |ui| ui.label("Status"));
    Sidebar::left("everything").show(ui, |ui| ui.label("Sidebar"));
    Page::new().show(ui, |ui| ui.label("Page"));
    Grid::new().show(ui, |grid| (0..3).for_each(|_| _ = grid.cell(|ui| Card::new("Cell").show(ui, |ui| ui.label("Text")))));
    Card::new("Title").show(ui, |ui| {
        for kind in [ButtonKind::Primary, ButtonKind::Secondary, ButtonKind::Quiet, ButtonKind::Danger] {
            Button::new("Button").kind(kind).show(ui);
        }
        TextInput::new(&mut text).hint("Hint").error(Some("Wrong")).show(ui);
        Dropdown::new(&mut choice, &[1, 2, 3], |n| n.to_string()).show(ui);
        Checkbox::new(&mut on, "Checkbox").show(ui);
        Switch::new(&mut on, "Switch").show(ui);
        Radio::new(&mut choice, 2, "Radio").show(ui);
        Tabs::new(&mut choice, &[1, 2, 3], |n| n.to_string()).show(ui);
        MenuBar::new().show(ui, |ui| Menu::new("Menu").show(ui, |ui| MenuItem::new("Item").show(ui)));
        Slider::new(&mut n, 0..=10).show(ui);
        Progress::new(0.5).show(ui);
        let columns = [Column::new("Column"), Column::new("Number").right()];
        let mut sort = Some(Sort { column: 0, descending: false });
        Table::new(&columns).sort(&mut sort).select(&mut Some(1)).show(ui, 3, |row| {
            row.text("Text");
            row.cell(|ui| ui.label("Label"));
        });
    });
    let dialog = Dialog::new("Dialog").status(Status::Info).text("Text").detail("Detail").cancel("Cancel").other("Other");
    dialog.show_with(ui, |ui| {
        TextInput::new(&mut text).autofocus().show(ui);
    });
    for status in [Status::Info, Status::Ok, Status::Warn, Status::Error] {
        notify(ui.ctx(), status, "Notice");
    }
    show_notices(ui);
}

#[test]
fn a_theme_is_whole_from_the_first_frame() {
    let ctx = with(Theme::new(Style::TECHNICAL, Palette::TEAL_LIGHT));
    let mut seen = false;
    frame(&ctx, vec![], |ui| {
        seen = true;
        let t = theme(ui);
        assert_eq!((&t.style, &t.palette, &t.fonts), (&Style::TECHNICAL, &Palette::TEAL_LIGHT, &Fonts::default()));
        assert_eq!(ui.style().spacing.button_padding, Style::TECHNICAL.padding, "egui's own widgets follow");
        assert!(!ui.visuals().dark_mode);
        everything(ui);
    });
    assert!(seen);
}

#[test]
fn a_change_waits_for_the_next_frame() {
    let ctx = Context::default();
    frame(&ctx, vec![], |ui| {
        assert_eq!(theme(ui).fonts, Fonts::EGUI, "components work without a theme installed");
        everything(ui);
        // In the middle of a frame, with text already drawn and the bundled fonts not loaded yet.
        install(ui.ctx(), Theme::new(Style::PLAIN, Palette::BRICK_DARK));
        assert_eq!(theme(ui).style, Style::SOFT);
        everything(ui);
    });
    frame(&ctx, vec![], |ui| {
        assert_eq!((&theme(ui).style, &theme(ui).fonts), (&Style::PLAIN, &Fonts::default()));
        everything(ui);
    });
}

#[test]
fn the_nearest_setting_wins_and_the_rest_follows_the_app() {
    let ctx = with(Theme::new(Style::SOFT, Palette::MONO_LIGHT));
    frame(&ctx, vec![], |ui| {
        theme_scope(
            ui,
            |t| t.accent(Color32::RED),
            |ui| {
                let t = theme(ui);
                assert_eq!((&t.style, t.palette.bg, t.palette.accent), (&Style::SOFT, Palette::MONO_LIGHT.bg, Color32::RED));
                theme_scope(
                    ui,
                    |t| t.style(Style::TECHNICAL),
                    |ui| {
                        ui.horizontal(|ui| {
                            let t = theme(ui);
                            assert_eq!(
                                (&t.style, t.palette.accent),
                                (&Style::TECHNICAL, Color32::RED),
                                "through a layout and two sections"
                            );
                            assert_eq!(ui.style().spacing.button_padding, Style::TECHNICAL.padding);
                        });
                    },
                );
                assert_eq!(theme(ui).style, Style::SOFT, "a section ends with its contents");
            },
        );
        assert_eq!(theme(ui).palette, Palette::MONO_LIGHT);
    });
}

#[test]
fn one_component_differs_without_touching_its_neighbours() {
    let ctx = with(Theme::new(Style::PLAIN, Palette::MONO_DARK));
    let shapes = frame(&ctx, vec![], |ui| {
        Button::new("a").show(ui);
        Button::new("b").style(Style::TECHNICAL).show(ui);
        Button::new("c").show(ui);
    });
    assert_eq!(cuts(&shapes), 1);
}

#[test]
fn every_component_draws_in_every_theme_and_with_every_bundled_font() {
    for style in Style::ALL {
        for (i, palette) in Palette::ALL.into_iter().enumerate() {
            let density = if i % 2 == 0 { Density::Compact } else { Density::Comfortable };
            let ctx = with(Theme::new(style.clone(), palette).density(density).text_size(20.0));
            assert!(frame(&ctx, vec![], everything).len() > 20, "{}", style.name);
        }
    }
    #[cfg(feature = "fonts")]
    frame(&with(Theme::default().fonts(Fonts::atkinson())), vec![], everything);
}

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
fn clicks_and_keys_change_values_and_a_disabled_component_ignores_them() {
    let ctx = with(Theme::default());
    let (mut on, mut off, mut n) = (false, false, 5);
    let mut run = |events, focus: bool| {
        let mut rects = [Rect::NOTHING; 3];
        frame(&ctx, events, |ui| {
            rects[0] = Switch::new(&mut on, "a").show(ui).rect;
            rects[1] = ui.add_enabled(false, Checkbox::new(&mut off, "b")).rect;
            let r = Slider::new(&mut n, 0..=10).width(200.0).show(ui);
            if focus {
                r.request_focus();
            }
            rects[2] = r.rect;
        });
        rects
    };
    let rects = run(vec![], false);
    for rect in &rects[..2] {
        run(button(rect.center(), true), false);
        run(button(rect.center(), false), false);
    }
    run(vec![], true);
    run(key(Key::ArrowRight), true);
    run(key(Key::ArrowRight), true);
    assert_eq!((on, off, n), (true, false, 7));
}

#[test]
fn wrong_numbers_do_not_stop_the_program_or_change_values() {
    let ctx = with(Theme::default().text_size(f32::NAN));
    let (mut nan, mut far, mut same) = (f32::NAN, 99.0, 1.0);
    frame(&ctx, vec![], |ui| {
        Slider::new(&mut nan, 0.0..=1.0).show(ui);
        Slider::new(&mut far, 0.0..=1.0).step(f64::NAN).show(ui);
        Slider::new(&mut same, 1.0..=1.0).width(-5.0).show(ui);
        Slider::new(&mut same, f64::NEG_INFINITY..=f64::NAN).show(ui);
        Progress::new(f32::NAN).show(ui);
        Tabs::new(&mut far, &[], |_| String::new()).show(ui);
        Dropdown::new(&mut far, &[], |_| "a long name ".repeat(50)).width(10.0).show(ui);
    });
    assert!(nan.is_nan());
    assert_eq!((far, same), (99.0, 1.0));
}

#[test]
fn text_is_readable_in_every_theme() {
    let mut bad = Vec::new();
    let mut check = |what: String, text: Color32, ground: Color32| {
        let c = contrast(text, ground);
        if c < 4.5 {
            bad.push(format!("{what}: {c:.2}"));
        }
    };
    let own = Palette::new("Own", Color32::from_rgb(20, 16, 30), Color32::from_rgb(235, 230, 245), Color32::from_rgb(167, 139, 250));
    let own_light =
        Palette::new("Own light", Color32::from_rgb(235, 232, 240), Color32::from_rgb(25, 20, 35), Color32::from_rgb(90, 60, 180));
    for palette in Palette::ALL.into_iter().chain([own, own_light]) {
        for style in Style::ALL {
            let t = Theme::new(style, palette.clone());
            let (p, card) = (&t.palette, t.card_fill());
            let name = format!("{} {}", t.style.name, p.name);
            for (what, c) in
                [("text", p.text), ("muted", p.muted), ("accent", p.accent), ("ok", p.ok), ("warn", p.warn), ("error", p.error)]
            {
                check(format!("{name} {what}"), c, card);
            }
            check(format!("{name} text on background"), p.text, p.bg);
            check(format!("{name} muted on background"), p.muted, p.bg);
            for (what, color, wash) in
                [("item", p.text, p.accent.gamma_multiply(0.22)), ("danger item", p.error, p.error.gamma_multiply(0.12))]
            {
                check(format!("{name} {what} in a list"), color, p.raised);
                check(format!("{name} {what} in a list, under the pointer"), color, p.raised.blend(wash));
            }
            check(format!("{name} text of a notice"), p.text, p.raised);
            check(format!("{name} shortcut in a list"), p.muted, p.raised);
            check(format!("{name} hint in a field"), p.muted, card.blend(p.text.gamma_multiply(0.07)));
            for (what, ground) in [("card", card), ("window", p.bg)] {
                check(
                    format!("{name} selected row on the {what}"),
                    p.text,
                    ground.blend(p.text.gamma_multiply(0.04)).blend(t.highlight(t.palette.accent)),
                );
            }
            for kind in [ButtonKind::Primary, ButtonKind::Secondary, ButtonKind::Quiet, ButtonKind::Danger] {
                for lit in [0.0, 1.0, 1.6] {
                    let (fill, _, text) = button_colors(&t, kind, lit);
                    check(format!("{name} {kind:?} at {lit}"), text, card.blend(fill));
                }
            }
        }
    }
    assert!(bad.is_empty(), "below 4.5:\n{}", bad.join("\n"));
}

#[test]
fn radio_and_tabs_choose_once_and_report_only_a_change() {
    let ctx = with(Theme::new(Style::PLAIN, Palette::MONO_DARK));
    let (mut n, mut page) = (1, 1);
    let mut run = |events| {
        let mut out = (Rect::NOTHING, Rect::NOTHING, 0);
        frame(&ctx, events, |ui| {
            Radio::new(&mut n, 1, "one").show(ui);
            let radio = Radio::new(&mut n, 2, "two").show(ui);
            let tabs = Tabs::new(&mut page, &[1, 2], |_| "wide enough".into()).show(ui);
            out = (radio.rect, tabs.rect, u32::from(radio.changed()) + u32::from(tabs.changed()));
        });
        out
    };
    let (radio, tabs, _) = run(vec![]);
    let second_tab = tabs.left_center() + vec2(150.0, 0.0);
    let mut changes = Vec::new();
    for at in [radio.center(), radio.center(), second_tab, second_tab] {
        run(button(at, true));
        changes.push(run(button(at, false)).2);
    }
    assert_eq!(changes, [1, 0, 1, 0]);
    assert_eq!((n, page), (2, 2));
}

#[test]
fn tabs_take_another_line_when_there_is_no_room() {
    let ctx = with(Theme::default());
    frame(&ctx, vec![], |ui| {
        let mut page = 0;
        let mut height = |width: f32| {
            ui.scope(|ui| {
                ui.set_max_width(width);
                let r = Tabs::new(&mut page, &[0, 1, 2, 3], |_| "A page".into()).show(ui);
                assert!(r.rect.width() <= width);
                r.rect.height()
            })
            .inner
        };
        assert!(height(200.0) > 1.5 * height(500.0));
    });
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
fn tabs_and_menus_leave_room_beside_them_in_every_style() {
    for style in Style::ALL {
        let ctx = with(Theme::new(style, Palette::MONO_DARK));
        frame(&ctx, vec![], |ui| {
            ui.set_max_width(400.0);
            let row = ui.horizontal(|ui| {
                Tabs::new(&mut 0, &[0, 1], |_| "A page".into()).show(ui);
                Menu::new("More").show(ui, |_| ());
            });
            assert!(row.response.rect.width() < 400.0);
        });
    }
}

#[test]
fn compact_takes_less_room_in_every_style_and_only_where_it_is_set() {
    for style in Style::ALL {
        let ctx = with(Theme::new(style, Palette::MONO_DARK));
        frame(&ctx, vec![], |ui| {
            let size = |ui: &mut Ui| Button::new("A button").show(ui).rect.size();
            let comfortable = size(ui);
            let compact = theme_scope(
                ui,
                |t| t.density(Density::Compact),
                |ui| {
                    assert_eq!(ui.spacing().item_spacing.y, theme(ui).gap(), "egui's own spacing follows");
                    size(ui)
                },
            );
            assert!(compact.x < comfortable.x && compact.y < comfortable.y, "{comfortable} {compact}");
            assert_eq!(size(ui), comfortable);
        });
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
fn components_with_a_style_of_their_own_wrap_and_leave_the_rest_as_it_was() {
    let ctx = with(Theme::default());
    frame(&ctx, vec![], |ui| {
        ui.set_max_width(300.0);
        let before = ui.style().clone();
        let row = ui.horizontal_wrapped(|ui| {
            for style in Style::ALL.into_iter().chain(Style::ALL) {
                Button::new("A button").style(style.clone()).show(ui);
                Menu::new("More").style(style).show(ui, |_| ());
            }
        });
        let size = row.response.rect.size();
        assert!(size.x <= 300.0 && size.y > 100.0, "{size}");
        assert_eq!(*ui.style(), before);
    });
}

/// Every text drawn, with its place.
fn texts(shapes: &[ClippedShape]) -> Vec<(String, Rect)> {
    fn walk(s: &Shape, out: &mut Vec<(String, Rect)>) {
        match s {
            Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            Shape::Text(t) => out.push((t.galley.text().to_owned(), s.visual_bounding_rect())),
            _ => {}
        }
    }
    let mut out = Vec::new();
    shapes.iter().for_each(|s| walk(&s.shape, &mut out));
    out
}

fn place(shapes: &[ClippedShape], text: &str) -> Pos2 {
    texts(shapes).into_iter().find(|(t, _)| t == text).unwrap_or_else(|| panic!("no “{text}”")).1.center()
}

/// Opens the dialog, then gives it one frame for each list of events. Returns the first answer and the last frame.
fn ask(ctx: &Context, dialog: &Dialog, steps: Vec<Vec<Event>>) -> (Option<Answer>, Vec<ClippedShape>) {
    let (mut answer, mut shapes) = (None, vec![]);
    for events in [vec![], vec![], vec![]].into_iter().chain(steps) {
        shapes = frame(ctx, events, |ui| answer = answer.or(dialog.clone().show(ui)));
        if answer.is_some() {
            break;
        }
    }
    (answer, shapes)
}

#[test]
fn a_dialog_answers_to_its_buttons_and_keys() {
    let dialog = Dialog::new("Save?").accept("Save").other("Don't save").cancel("Cancel");
    for (label, answer) in [("Save", Answer::Accept), ("Don't save", Answer::Other), ("Cancel", Answer::Cancel)] {
        let ctx = with(Theme::default());
        let at = place(&ask(&ctx, &dialog, vec![]).1, label);
        assert_eq!(ask(&ctx, &dialog, vec![button(at, true), button(at, false)]).0, Some(answer));
    }
    let by = |dialog: &Dialog, k| ask(&with(Theme::default()), dialog, vec![key(k)]).0;
    assert_eq!(by(&dialog, Key::Enter), Some(Answer::Accept));
    assert_eq!(by(&dialog, Key::Escape), Some(Answer::Cancel));
    assert_eq!(by(&dialog.clone().danger(), Key::Enter), None);
    assert_eq!(by(&dialog.clone().ready(false), Key::Enter), None);
    assert_eq!(by(&Dialog::new("Done"), Key::Escape), Some(Answer::Cancel));
    let ctx = with(Theme::default());
    let beside = pos2(5.0, 5.0);
    assert_eq!(ask(&ctx, &dialog, vec![button(beside, true), button(beside, false)]).0, None);
}

#[test]
fn the_key_that_opens_a_dialog_does_not_answer_it_nor_the_other_way_round() {
    let ctx = with(Theme::default());
    let (mut open, mut opened, mut answers) = (false, 0, vec![]);
    let mut run = |events, focus: bool| {
        let mut focused = false;
        frame(&ctx, events, |ui| {
            let mut dialog = |ui: &mut Ui, open: &mut bool| {
                if *open && let Some(answer) = Dialog::new("Sure?").cancel("Cancel").show(ui) {
                    answers.push(answer);
                    *open = false;
                }
            };
            // Before and after the button, since either order is usual.
            if opened > 1 {
                dialog(ui, &mut open);
            }
            let r = Button::new("Ask").show(ui);
            if focus {
                r.request_focus();
            }
            if r.clicked() {
                open = true;
                opened += 1;
            }
            if opened <= 1 {
                dialog(ui, &mut open);
            }
            focused = r.has_focus();
        });
        (open, focused)
    };
    run(vec![], true);
    for _ in 0..2 {
        assert!(run(key(Key::Enter), false).0, "opens and stays open");
        for _ in 0..3 {
            assert_eq!(run(vec![], false), (true, false), "what is behind gives up the keyboard");
        }
        run(key(Key::Enter), false);
        for _ in 0..3 {
            assert!(!run(vec![], false).0, "stays closed");
        }
        run(vec![], true);
    }
    assert_eq!((opened, answers), (2, vec![Answer::Accept; 2]));
}

#[test]
fn a_field_in_a_dialog_has_the_keyboard_at_once_and_enter_in_it_accepts() {
    let ctx = with(Theme::default());
    let (mut name, mut on, mut answer, mut focused) = (String::new(), false, None, false);
    let steps = [vec![], vec![], vec![], vec![Event::Text("abc".into())], vec![], key(Key::Enter)];
    for events in steps {
        assert_eq!(answer, None);
        frame(&ctx, events, |ui| {
            let ready = !name.is_empty();
            answer = Dialog::new("Name").ready(ready).show_with(ui, |ui| {
                let r = TextInput::new(&mut name).autofocus().show(ui);
                focused |= r.has_focus();
                Checkbox::new(&mut on, "On").show(ui);
            });
        });
    }
    assert!(focused);
    assert_eq!((name.as_str(), answer), ("abc", Some(Answer::Accept)));

    // A component that has the keyboard uses the key for itself.
    let ctx = with(Theme::default());
    let mut answer = None;
    for (i, events) in [vec![], vec![], vec![], key(Key::Enter), vec![]].into_iter().enumerate() {
        frame(&ctx, events, |ui| {
            answer = answer.or(Dialog::new("Name").show_with(ui, |ui| {
                let r = Checkbox::new(&mut on, "On").show(ui);
                if i == 2 {
                    r.request_focus();
                }
            }));
        });
    }
    assert_eq!((on, answer), (true, None));
}

#[test]
fn escape_closes_a_list_before_the_dialog_it_is_in_and_the_front_dialog_first() {
    let ctx = with(Theme::default());
    let (mut n, mut at, mut answer) = (1, Pos2::ZERO, None);
    let mut run = |events| {
        frame(&ctx, events, |ui| {
            answer = answer.or(Dialog::new("Pick").show_with(ui, |ui| {
                at = Dropdown::new(&mut n, &[1, 2], |n| n.to_string()).show(ui).rect.center();
            }));
        });
        (at, answer, egui::Popup::is_any_open(&ctx))
    };
    run(vec![]);
    run(vec![]);
    let at = run(vec![]).0;
    run(button(at, true));
    run(button(at, false));
    assert!(run(vec![]).2, "the list is open");
    run(key(Key::Escape));
    assert_eq!((run(vec![]).1, run(vec![]).2), (None, false));
    run(key(Key::Escape));
    assert_eq!(run(vec![]).1, Some(Answer::Cancel));

    let ctx = with(Theme::default());
    let mut answers = (None, None);
    for events in [vec![], vec![], vec![], key(Key::Escape)] {
        frame(&ctx, events, |ui| {
            answers.0 = Dialog::new("Behind").show(ui);
            answers.1 = Dialog::new("In front").show(ui);
        });
    }
    assert_eq!(answers, (None, Some(Answer::Cancel)));
}

#[test]
fn a_dialog_has_the_theme_of_its_section_and_leaves_no_trace_in_it() {
    let ctx = with(Theme::new(Style::PLAIN, Palette::MONO_DARK));
    let mut seen = 0;
    for _ in 0..3 {
        frame(&ctx, vec![], |ui| {
            theme_scope(
                ui,
                |t| t.style(Style::TECHNICAL),
                |ui| {
                    let before = ui.cursor();
                    Dialog::new("One").accent(Color32::RED).show_with(ui, |ui| {
                        assert_eq!((&theme(ui).style, theme(ui).palette.accent), (&Style::TECHNICAL, Color32::RED));
                        assert_eq!(ui.spacing().button_padding, Style::TECHNICAL.padding, "egui's own widgets follow");
                        seen += 1;
                    });
                    assert_eq!(ui.cursor(), before);
                },
            );
        });
    }
    assert!(seen >= 3);
}

#[test]
fn the_buttons_of_a_dialog_stay_in_a_small_window() {
    let window = Rect::from_min_size(Pos2::ZERO, vec2(260.0, 240.0));
    for style in Style::ALL {
        let ctx = with(Theme::new(style.clone(), Palette::MONO_DARK));
        let dialog = Dialog::new("A title that takes two lines")
            .text("Some text. ".repeat(200))
            .detail("a line\n".repeat(200))
            .accept("Accept")
            .cancel("Cancel")
            .other("Something else");
        let mut shapes = vec![];
        for _ in 0..5 {
            let mut out = ctx.run_ui(RawInput { screen_rect: Some(window), ..Default::default() }, |ui| {
                dialog.clone().show(ui);
            });
            out.textures_delta.clear();
            shapes = out.shapes;
        }
        let upper = style.caps;
        for label in ["Accept", "Cancel", "Something else"] {
            let label = if upper { label.to_uppercase() } else { label.into() };
            let at = place(&shapes, &label);
            assert!(window.shrink(20.0).contains(at), "{} {label} {at}", style.name);
        }
    }
}

/// The notices shown at each of these times, with the pointer where it is given.
fn notices(ctx: &Context, time: f64, events: Vec<Event>, mut draw: impl FnMut(&mut Ui)) -> (Vec<(String, Rect)>, std::time::Duration) {
    let run = |time, events, draw: &mut dyn FnMut(&mut Ui)| {
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(600.0, 800.0));
        let mut out = ctx.run_ui(RawInput { screen_rect: Some(screen), time: Some(time), events, ..Default::default() }, |ui| {
            draw(ui);
            show_notices(ui);
        });
        out.textures_delta.clear();
        out
    };
    run(time, events, &mut draw);
    // egui draws the first frame of an area unseen, and asks for the next at once.
    run(time + 0.01, vec![], &mut |_| ());
    // The one after a request is also immediate.
    run(time + 0.4, vec![], &mut |_| ());
    let out = run(time + 0.5, vec![], &mut |_| ());
    (texts(&out.shapes), out.viewport_output[&egui::ViewportId::ROOT].repaint_delay)
}

#[test]
fn notices_go_by_themselves_and_only_wake_the_app_for_that() {
    let ctx = with(Theme::default());
    let names = |list: &[(String, Rect)]| list.iter().map(|(t, _)| t.clone()).collect::<Vec<_>>();
    // Given long after the frame before, whose time must not count.
    let (list, wait) = notices(&ctx, 100.0, vec![], |ui| {
        notify(ui.ctx(), Status::Ok, "saved");
        notify(ui.ctx(), Status::Error, "failed");
        notify(ui.ctx(), Status::Ok, "saved");
    });
    assert_eq!(names(&list), ["failed", "saved"], "the same one is not shown twice");
    assert!((3.0..4.0).contains(&wait.as_secs_f64()), "{wait:?}");
    let (list, wait) = notices(&ctx, 105.0, vec![], |_| ());
    assert_eq!(names(&list), ["failed"]);
    assert!((6.0..7.0).contains(&wait.as_secs_f64()), "{wait:?}");
    let (list, wait) = notices(&ctx, 113.0, vec![], |_| ());
    assert!(list.is_empty() && wait > std::time::Duration::from_secs(1000), "{wait:?}");
    let (list, _) = notices(&ctx, 200.0, vec![], |ui| (0..9).for_each(|i| notify(ui.ctx(), Status::Info, i.to_string())));
    assert_eq!(names(&list), ["5", "6", "7", "8"]);
}

#[test]
fn a_notice_waits_under_the_pointer_and_a_click_sends_it_away() {
    let ctx = with(Theme::default());
    let (list, _) = notices(&ctx, 10.0, vec![], |ui| {
        notify(ui.ctx(), Status::Ok, "first");
        notify(ui.ctx(), Status::Ok, "second");
    });
    let at = list[0].1.center();
    notices(&ctx, 11.0, vec![Event::PointerMoved(at)], |_| ());
    assert_eq!(notices(&ctx, 60.0, vec![], |_| ()).0.len(), 2, "held");
    notices(&ctx, 61.0, button(at, true), |_| ());
    let (list, _) = notices(&ctx, 61.5, button(at, false), |_| ());
    assert_eq!(list.iter().map(|(t, _)| t.as_str()).collect::<Vec<_>>(), ["second"]);
    notices(&ctx, 62.0, vec![Event::PointerMoved(Pos2::ZERO)], |_| ());
    assert!(notices(&ctx, 65.0, vec![], |_| ()).0.is_empty());
}

/// egui writes this over what does not lie on whole points, in debug builds.
#[test]
fn dialogs_and_notices_lie_on_whole_points_at_every_text_size() {
    for size in [11.0, 13.3, 15.0, 17.7] {
        for style in Style::ALL {
            let ctx = with(Theme::new(style.clone(), Palette::MONO_DARK).text_size(size));
            for _ in 0..4 {
                let shapes = frame(&ctx, vec![], |ui| {
                    Dialog::new("Title").status(Status::Ok).text("Text").detail("Detail").cancel("Cancel").show(ui);
                    notify(ui.ctx(), Status::Ok, "Notice");
                    show_notices(ui);
                });
                assert!(!texts(&shapes).iter().any(|(t, _)| t.contains("Unaligned")), "{} at {size}", style.name);
            }
        }
    }
}

#[test]
fn a_scroll_bar_covers_nothing_and_takes_no_room_when_it_is_not_needed() {
    let ctx = with(Theme::default());
    let width = |rows: usize| {
        let mut width = 0.0;
        for _ in 0..30 {
            frame(&ctx, vec![], |ui| {
                ui.set_width(300.0);
                egui::ScrollArea::vertical().id_salt(rows).show(ui, |ui| {
                    width = ui.available_width();
                    (0..rows).for_each(|_| _ = Button::new("A button").show(ui));
                });
            });
        }
        width
    };
    assert_eq!(width(2), 300.0);
    assert!(width(100) <= 300.0 - ctx.global_style().spacing.scroll.bar_width);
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

/// Draws a whole window a few times, and returns the texts of the last frame.
fn window(ctx: &Context, mut draw: impl FnMut(&mut Ui)) -> Vec<(String, Rect)> {
    let mut shapes = vec![];
    (0..40).for_each(|_| shapes = frame(ctx, vec![], &mut draw));
    texts(&shapes)
}

fn find(texts: &[(String, Rect)], text: &str) -> Option<Rect> {
    texts.iter().find(|(t, _)| t == text).map(|(_, r)| *r)
}

#[test]
fn a_window_is_divided_between_its_parts_in_every_style() {
    for style in Style::ALL {
        let ctx = with(Theme::new(style.clone(), Palette::MONO_DARK));
        let mut rest = Rect::NOTHING;
        let shown = window(&ctx, |ui| {
            MenuBar::new().docked().show(ui, |ui| ui.label("menu"));
            StatusBar::new().show(ui, |ui| ui.label("status"));
            Sidebar::left("a").width(150.0).show(ui, |ui| ui.label("left"));
            Sidebar::right("b").width(100.0).show(ui, |ui| ui.label("right"));
            Page::new().show(ui, |ui| rest = ui.max_rect());
            notify(ui.ctx(), Status::Ok, "notice");
            show_notices(ui);
        });
        let at = |t: &str| find(&shown, t).unwrap_or_else(|| panic!("{}: no {t}", style.name));
        assert!(at("menu").bottom() < rest.top() && at("status").top() > rest.bottom(), "{}: {rest}", style.name);
        assert!(at("left").right() < rest.left() && at("right").left() > rest.right(), "{}: {rest}", style.name);
        assert!((150.0..250.0).contains(&rest.left()) && at("status").bottom() <= 800.0, "{}: {rest}", style.name);
        assert!(at("notice").bottom() < at("status").top() - 10.0, "above the status bar");
        assert!(at("menu").left() < 30.0 && at("status").left() < 30.0, "they reach the edges");
    }
}

#[test]
fn the_parts_of_a_window_have_a_theme_of_their_own_when_given() {
    let ctx = with(Theme::new(Style::SOFT, Palette::MONO_DARK));
    let mut seen = vec![];
    frame(&ctx, vec![], |ui| {
        seen.clear();
        let mut see = |ui: &mut Ui| seen.push((theme(ui).style.name.clone(), ui.spacing().button_padding == theme(ui).padding()));
        MenuBar::new().docked().style(Style::PLAIN).show(ui, &mut see);
        StatusBar::new().style(Style::TECHNICAL).show(ui, &mut see);
        Sidebar::left("a").style(Style::OUTLINE).show(ui, &mut see);
        Page::new().style(Style::RAISED).show(ui, &mut see);
        see(ui);
    });
    let names: Vec<_> = seen.iter().map(|(n, _)| n.as_ref()).collect();
    assert_eq!(names, ["Plain", "Technical", "Outline", "Raised", "Soft"]);
    assert!(seen.iter().all(|(_, follows)| *follows), "egui's own widgets follow: {seen:?}");
}

#[test]
fn a_sidebar_opens_and_closes_and_the_page_takes_its_room() {
    let ctx = with(Theme::default());
    let left = |mut open: bool| {
        let mut left = 0.0;
        for i in 0..40 {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 800.0))),
                time: Some(f64::from(u8::from(open)) * 10.0 + f64::from(i) * 0.1),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                Sidebar::left("a").open(&mut open).show(ui, |_| ());
                Page::new().show(ui, |ui| left = ui.max_rect().left());
            });
            out.textures_delta.clear();
        }
        left
    };
    let closed = left(false);
    assert!(closed < 30.0, "{closed}");
    let open = left(true);
    assert!((220.0..260.0).contains(&open), "{open}");
}

#[test]
fn a_fixed_page_gives_a_long_table_the_height_there_is() {
    let ctx = with(Theme::default());
    let (mut drawn, mut bottom) = (0, 0.0);
    window(&ctx, |ui| {
        drawn = 0;
        StatusBar::new().show(ui, |ui| ui.label("status"));
        Page::new().fixed().show(ui, |ui| {
            Table::new(&[Column::new("A")]).show(ui, 100_000, |_| drawn += 1);
            bottom = ui.min_rect().bottom();
        });
    });
    assert!((15..25).contains(&drawn), "{drawn}");
    assert!((700.0..780.0).contains(&bottom), "{bottom}");
}

#[test]
fn a_menu_in_a_docked_bar_opens() {
    let ctx = with(Theme::default());
    let run = |events| {
        let mut open = false;
        frame(&ctx, events, |ui| {
            MenuBar::new().docked().show(ui, |ui| open = Menu::new("File").show(ui, |ui| MenuItem::new("Item").show(ui)).is_some());
            Page::new().show(ui, |_| ());
        });
        open
    };
    run(vec![]);
    run(button(pos2(25.0, 18.0), true));
    run(button(pos2(25.0, 18.0), false));
    assert!(run(vec![]));
}

#[test]
fn no_window_is_too_small() {
    for style in Style::ALL {
        let ctx = with(Theme::new(style, Palette::MONO_DARK));
        for size in (0..=75).rev().map(|i| i as f32 * 4.0) {
            for screen in [vec2(size, 800.0), vec2(600.0, size), vec2(size, size)] {
                let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, screen)), ..Default::default() };
                let mut out = ctx.run_ui(input, everything);
                out.textures_delta.clear();
                let _ = ctx.tessellate(out.shapes, 1.0);
            }
        }
    }
}

/// What components look like in this theme, also with the pointer on them, with the keyboard and while open.
fn looks(theme: &Theme) -> String {
    let long = "A text that is long enough to need more than one line. ".repeat(12);
    let run = |events: Vec<Vec<Event>>, scene: &dyn Fn(&mut Ui)| {
        let ctx = with(theme.clone());
        let mut time = 0.0;
        let mut shapes = vec![];
        for events in [vec![], vec![], vec![]].into_iter().chain(events).chain((0..4).map(|_| vec![])) {
            time += 1.0;
            let screen = Rect::from_min_size(Pos2::ZERO, vec2(600.0, 800.0));
            let mut out = ctx.run_ui(RawInput { screen_rect: Some(screen), time: Some(time), events, ..Default::default() }, scene);
            out.textures_delta.clear();
            shapes = out.shapes;
        }
        format!("{shapes:?}")
    };
    let card = |ui: &mut Ui| {
        Card::new("Title").show(ui, |ui| {
            Button::new("Button").tooltip(&long).show(ui);
            TextInput::new(&mut String::new()).hint("Hint").show(ui);
            Progress::new(0.5).show(ui);
            Slider::new(&mut 3, 0..=9).show(ui);
            Tabs::new(&mut 1, &[1, 2], |n| n.to_string()).show(ui);
            Checkbox::new(&mut true, "Checkbox").show(ui);
            Switch::new(&mut true, "Switch").show(ui);
            let columns = [Column::new("Own").width(500.0), Column::new("Shared")];
            Table::new(&columns).select(&mut Some(1)).show(ui, 3, |row| row.text("Text"));
        });
    };
    let list = |ui: &mut Ui| _ = Dropdown::new(&mut 1, &(0..99).collect::<Vec<_>>(), |n| n.to_string()).show(ui);
    let menu = |ui: &mut Ui| _ = Menu::new("Menu").show(ui, |ui| MenuItem::new("Item").show(ui));
    let parts = |ui: &mut Ui| {
        Sidebar::left("side").show(ui, |ui| ui.label("Side"));
        Grid::new().show(ui, |grid| (0..3).for_each(|n| _ = grid.cell(|ui| Button::new(n.to_string()).show(ui))));
        notify(ui.ctx(), Status::Info, "Notice");
        show_notices(ui);
    };
    let dialog = |ui: &mut Ui| _ = Dialog::new("Dialog").detail("line\n".repeat(99)).show(ui);
    // Where the first component is in every style.
    let at = pos2(40.0, 50.0);
    let first = pos2(20.0, 15.0);
    let click = || vec![[button(first, true), button(first, false)].concat()];
    [
        run(vec![vec![Event::PointerMoved(at)]], &card),
        run(vec![key(Key::Tab)], &card),
        run(click(), &list),
        run(click(), &menu),
        run(vec![], &parts),
        run(vec![], &dialog),
    ]
    .concat()
}

/// Something that can be set, and one way to set it.
type Change<T> = (&'static str, fn(&mut T));

#[test]
fn every_size_and_every_part_of_a_style_makes_a_difference() {
    // Taken apart, so that this does not compile until a new one is added below.
    let Sizes {
        menu_width: _,
        list_height: _,
        tooltip_width: _,
        dialog_width: _,
        detail_height: _,
        sidebar_width: _,
        notice_width: _,
        column_width: _,
        cell_width: _,
        mark: _,
        switch: _,
        handle: _,
        progress: _,
    } = Sizes::DEFAULT;
    let sizes: [Change<Sizes>; 13] = [
        ("menu_width", |s| s.menu_width = 250.0),
        ("list_height", |s| s.list_height = 200.0),
        ("tooltip_width", |s| s.tooltip_width = 200.0),
        ("dialog_width", |s| s.dialog_width = 300.0),
        ("detail_height", |s| s.detail_height = 90.0),
        ("sidebar_width", |s| s.sidebar_width = 130.0),
        ("notice_width", |s| s.notice_width = 200.0),
        ("column_width", |s| s.column_width = 300.0),
        ("cell_width", |s| s.cell_width = 150.0),
        ("mark", |s| s.mark = 24.0),
        ("switch", |s| s.switch = vec2(50.0, 24.0)),
        ("handle", |s| s.handle = 12.0),
        ("progress", |s| s.progress = 20.0),
    ];
    let Style {
        name: _,
        corner: _,
        cut: _,
        flat: _,
        border: _,
        fill: _,
        field: _,
        bar: _,
        tabs: _,
        rows: _,
        shadow: _,
        shadow_strength: _,
        highlight: _,
        hover: _,
        focus: _,
        ornaments: _,
        caps: _,
        padding: _,
        height: _,
        gap: _,
        card_padding: _,
    } = Style::SOFT;
    let styles: [Change<Style>; 20] = [
        ("corner", |s| s.corner = 2.0),
        ("cut", |s| s.cut = 6.0),
        ("flat", |s| s.flat = true),
        ("border", |s| s.border = 2.0),
        ("fill", |s| s.fill = Fill::Solid),
        ("field", |s| s.field = Field::Boxed),
        ("bar", |s| s.bar = Bar::Blocks),
        ("tabs", |s| s.tabs = TabBar::Line),
        ("rows", |s| s.rows = Rows::Stripes),
        ("shadow", |s| s.shadow = 40),
        ("shadow_strength", |s| s.shadow_strength = 0.5),
        ("highlight", |s| s.highlight = 0.5),
        ("hover", |s| s.hover = 0.5),
        ("focus", |s| s.focus = 4.0),
        ("ornaments", |s| s.ornaments = true),
        ("caps", |s| s.caps = true),
        ("padding", |s| s.padding = vec2(20.0, 6.0)),
        ("height", |s| s.height = 44.0),
        ("gap", |s| s.gap = 20.0),
        ("card_padding", |s| s.card_padding = 30.0),
    ];
    let usual = looks(&Theme::default());
    assert!(usual == looks(&Theme::default()), "the same theme always looks the same");
    for (name, change) in sizes {
        assert!(usual != looks(&Theme::default().sizes(change)), "{name}");
    }
    for (name, change) in styles {
        assert!(usual != looks(&Theme::default().style(Style::SOFT.with(change))), "{name}");
    }
}

#[test]
fn sizes_that_are_no_use_do_not_stop_the_program() {
    for bad in [f32::NAN, -5.0, 0.0, f32::INFINITY, f32::MAX] {
        let sizes = |s: &mut Sizes| {
            *s = Sizes {
                menu_width: bad,
                list_height: bad,
                tooltip_width: bad,
                dialog_width: bad,
                detail_height: bad,
                sidebar_width: bad,
                notice_width: bad,
                column_width: bad,
                cell_width: bad,
                mark: bad,
                switch: vec2(bad, bad),
                handle: bad,
                progress: bad,
            };
        };
        for style in Style::ALL {
            let style = style.with(|s| (s.shadow_strength, s.highlight, s.hover, s.focus) = (bad, bad, bad, bad));
            looks(&Theme::default().style(style).sizes(sizes));
        }
    }
    let (usual, bad) = (Theme::default(), Theme::default().sizes(|s| (s.mark, s.handle, s.menu_width) = (f32::NAN, -1.0, -1.0)));
    assert!(looks(&usual) == looks(&bad), "they count as the default");
}

#[test]
fn a_width_of_its_own_comes_before_that_of_the_theme_also_a_small_one() {
    let ctx = with(Theme::default().sizes(|s| (s.sidebar_width, s.dialog_width) = (300.0, 500.0)));
    let (mut theirs, mut own) = (0.0, 0.0);
    window(&ctx, |ui| {
        Sidebar::left("theirs").show(ui, |ui| theirs = ui.max_rect().width());
        Sidebar::right("own").width(50.0).show(ui, |ui| own = ui.max_rect().width());
    });
    assert!(theirs > 200.0 && own < 50.0, "{theirs} {own}");

    let ctx = with(Theme::default());
    let mut lefts = vec![];
    window(&ctx, |ui| {
        let columns = [Column::new("a").width(24.0), Column::new("b")];
        Table::new(&columns).show(ui, 1, |row| {
            lefts.clear();
            row.cell(|ui| lefts.push(ui.max_rect().left()));
            row.cell(|ui| lefts.push(ui.max_rect().left()));
        });
    });
    assert_eq!(lefts[1] - lefts[0], 24.0);
}

#[test]
fn an_app_decides_how_many_notices_there_are_where_and_for_how_long() {
    let shown = |notices: Notices, times: &[f64]| {
        let ctx = with(Theme::default());
        let mut lists = vec![];
        let mut wait = std::time::Duration::ZERO;
        for (i, &time) in times.iter().enumerate() {
            for (step, late) in [0.0, 0.01, 0.4, 0.5].into_iter().enumerate() {
                let screen = Rect::from_min_size(Pos2::ZERO, vec2(600.0, 800.0));
                let input = RawInput { screen_rect: Some(screen), time: Some(time + late), ..Default::default() };
                let mut out = ctx.run_ui(input, |ui| {
                    MenuBar::new().docked().show(ui, |ui| ui.label("menu"));
                    StatusBar::new().show(ui, |ui| ui.label("status"));
                    if i == 0 && step == 0 {
                        (0..6).for_each(|i| notify(ui.ctx(), Status::Info, i.to_string()));
                    }
                    notices.clone().show(ui);
                });
                out.textures_delta.clear();
                wait = out.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
                if step == 3 {
                    lists.push(texts(&out.shapes));
                }
            }
        }
        (lists, wait)
    };
    let count = |list: &[(String, Rect)]| list.iter().filter(|(t, _)| t != "menu" && t != "status").count();

    let (lists, _) = shown(Notices::new().most(6).time(Status::Info, 1.0), &[10.0, 11.5]);
    assert_eq!(lists.iter().map(|l| count(l)).collect::<Vec<_>>(), [6, 0]);
    let (lists, wait) = shown(Notices::new().most(2).time(Status::Info, f64::INFINITY), &[10.0, 1e6]);
    assert_eq!(lists.iter().map(|l| count(l)).collect::<Vec<_>>(), [2, 2]);
    assert!(wait > std::time::Duration::from_secs(1000), "{wait:?}: one that stays does not wake the app");
    assert_eq!(count(&shown(Notices::new().most(0), &[10.0]).0[0]), 0);

    use egui::Align2;
    let places = |corner| {
        let (lists, _) = shown(Notices::new().corner(corner), &[10.0]);
        let at = |t: &str| find(&lists[0], t).unwrap();
        (at("5"), at("4"), at("menu"), at("status"))
    };
    let (new, old, menu, _) = places(Align2::LEFT_TOP);
    assert!(new.left() < 100.0 && menu.bottom() < new.top() && new.bottom() < old.top(), "{new} {old} {menu}");
    let (new, old, _, status) = places(Align2::RIGHT_BOTTOM);
    assert!(new.left() > 200.0 && new.bottom() < status.top() && old.bottom() < new.top(), "{new} {old} {status}");
    let (new, ..) = places(Align2::CENTER_BOTTOM);
    assert!((100.0..250.0).contains(&new.left()), "{new}");
}

#[test]
fn marks_and_sizes_grow_with_the_text() {
    let width = |text_size: f32| {
        let ctx = with(Theme::default().text_size(text_size));
        let mut widths = [0.0; 3];
        window(&ctx, |ui| {
            Sidebar::left("side").show(ui, |ui| widths[0] = ui.max_rect().width());
            widths[1] = Checkbox::new(&mut true, "").show(ui).rect.width();
            widths[2] = Switch::new(&mut true, "").show(ui).rect.width();
        });
        widths
    };
    let (usual, double) = (width(13.5), width(27.0));
    assert_eq!((usual[1], usual[2], double[1], double[2]), (18.0, 36.0, 36.0, 72.0));
    assert!(double[0] > usual[0] + 200.0, "{usual:?} {double:?}");
}

#[test]
fn a_grid_has_as_many_columns_as_fit_and_fills_the_width() {
    let ctx = with(Theme::default());
    // The cells in a grid with this much room, and where what comes after it starts.
    let lay = |room: f32, grid: Grid| {
        let (mut cells, mut after) = (vec![], 0.0);
        frame(&ctx, vec![], |ui| {
            cells.clear();
            ui.set_max_width(room);
            grid.clone().show(ui, |grid| {
                for i in 0..5 {
                    let place =
                        |ui: &mut Ui| ui.allocate_exact_size(vec2(ui.available_width(), 10.0 + 5.0 * i as f32), egui::Sense::hover()).0;
                    cells.push(grid.cell(place));
                }
            });
            after = ui.cursor().top();
        });
        let columns = cells.iter().filter(|c| c.top() == cells[0].top()).count();
        (columns, cells, after)
    };
    let gap = Theme::default().gap();
    let of = |width: f32| Grid::new().min_width(width);
    assert_eq!(lay(320.0 + 2.0 * gap, of(100.0)).0, 3);
    assert_eq!(lay(300.0 + 2.0 * gap, of(100.0)).0, 3, "that just fit");
    assert_eq!(lay(299.0 + 2.0 * gap, of(100.0)).0, 2);
    let (_, cells, after) = lay(320.0 + 2.0 * gap, of(100.0));
    assert_eq!(cells.iter().map(|c| c.width()).collect::<Vec<_>>(), [106.0; 5], "they share all the room there is");
    assert_eq!(cells[1].left() - cells[0].right(), gap);
    assert_eq!(cells[3].top(), cells[2].bottom() + gap, "below the highest of the row above");
    assert_eq!(after, cells[4].bottom() + gap);

    let (columns, cells, _) = lay(60.0, of(100.0));
    assert_eq!((columns, cells[0].width()), (1, 60.0), "narrower than the least when there is no room");
    assert_eq!(lay(500.0, of(100.0).max_columns(2)).0, 2);
    for (room, grid) in
        [(0.0, Grid::new()), (500.0, of(0.0)), (500.0, of(f32::NAN)), (500.0, of(100.0).max_columns(0)), (500.0, of(f32::MAX))]
    {
        lay(room, grid);
    }
    let mut endless = 0;
    frame(&ctx, vec![], |ui| {
        ui.set_max_width(f32::INFINITY);
        of(100.0).show(ui, |grid| endless = grid.columns());
    });
    assert_eq!(endless, 1);
}

/// Draws a title bar once for each list of events, and returns what the window was told to do and the last texts.
fn title_bar(
    ctx: &Context,
    maximized: bool,
    steps: Vec<Vec<Event>>,
    mut draw: impl FnMut(&mut Ui),
) -> (Vec<egui::ViewportCommand>, Vec<(String, Rect)>) {
    let (mut told, mut shown) = (vec![], vec![]);
    for events in (0..4).map(|_| vec![]).chain(steps) {
        let mut input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 800.0))), events, ..Default::default() };
        input.viewports.entry(egui::ViewportId::ROOT).or_default().maximized = Some(maximized);
        let mut out = ctx.run_ui(input, &mut draw);
        out.textures_delta.clear();
        told.extend(
            out.viewport_output[&egui::ViewportId::ROOT]
                .commands
                .iter()
                .filter(|c| !matches!(c, egui::ViewportCommand::SetTheme(_)))
                .cloned(),
        );
        shown = texts(&out.shapes);
    }
    (told, shown)
}

#[test]
fn a_title_bar_moves_resizes_and_closes_the_window_also_behind_a_dialog() {
    use egui::{ResizeDirection as To, ViewportCommand as Do};
    let click = |at| vec![[button(at, true), button(at, false)].concat(), vec![]];
    let double = |at| [click(at), click(at)].concat();
    let press = |at: Pos2| vec![vec![Event::PointerMoved(at)], button(at, true), vec![Event::PointerMoved(at + vec2(30.0, 30.0))], vec![]];
    let free = pos2(180.0, 20.0);
    for dialog in [false, true] {
        let told = |maximized, steps| {
            let ctx = with(Theme::default());
            title_bar(&ctx, maximized, steps, |ui| {
                TitleBar::new("Title").show(ui, |_| ());
                if dialog {
                    Dialog::new("Dialog").show(ui);
                }
            })
            .0
        };
        assert_eq!(told(false, click(pos2(580.0, 20.0))), [Do::Close], "dialog: {dialog}");
        assert_eq!(told(false, click(pos2(542.0, 20.0))), [Do::Maximized(true)]);
        assert_eq!(told(true, click(pos2(542.0, 20.0))), [Do::Maximized(false)]);
        assert_eq!(told(false, click(pos2(504.0, 20.0))), [Do::Minimized(true)]);
        assert_eq!(told(false, double(free)), [Do::Maximized(true)]);
        assert_eq!(told(false, press(free)), [Do::StartDrag]);
        // The system takes the pointer, so the release never comes.
        assert_eq!(told(false, [press(free), press(free)].concat()), [Do::StartDrag, Do::StartDrag]);
        assert_eq!(told(false, [press(free), click(pos2(580.0, 20.0))].concat()), [Do::StartDrag, Do::Close]);
        for (at, to) in [
            (pos2(300.0, 1.0), To::North),
            (pos2(300.0, 799.0), To::South),
            (pos2(1.0, 400.0), To::West),
            (pos2(599.0, 400.0), To::East),
            (pos2(1.0, 1.0), To::NorthWest),
            (pos2(10.0, 799.0), To::SouthWest),
            (pos2(599.0, 10.0), To::NorthEast),
            (pos2(599.0, 799.0), To::SouthEast),
        ] {
            assert_eq!(told(false, press(at)), [Do::BeginResize(to)], "{at} dialog: {dialog}");
            assert!(!told(true, press(at)).iter().any(|c| matches!(c, Do::BeginResize(_))), "not while it fills the screen");
        }
    }
}

#[test]
fn a_title_bar_holds_components_and_what_it_is_told_to() {
    use egui::{Align, ViewportCommand as Do};
    let ctx = with(Theme::default());
    let lay = |bar: TitleBar, words: &str| {
        let shown = title_bar(&ctx, false, vec![], |ui| _ = bar.clone().show(ui, |ui| ui.label(words))).1;
        (find(&shown, "Title"), find(&shown, words).unwrap())
    };
    let (title, words) = lay(TitleBar::new("Title"), "words");
    assert!((title.unwrap().center().x - 300.0).abs() < 1.0 && words.left() < 20.0, "in the middle of the window");
    let (title, words) = lay(TitleBar::new("Title"), &"wide ".repeat(12));
    assert!(title.unwrap().left() > words.right(), "beside what reaches that far");
    let (title, words) = lay(TitleBar::new("Title").title_at(Align::Min), "words");
    assert!(title.unwrap().right() < words.left());
    let (title, _) = lay(TitleBar::new("Title").title_at(Align::Max), "words");
    assert!((400.0..486.0).contains(&title.unwrap().right()));
    let (_, words) = lay(TitleBar::new("Title").buttons_left(), "words");
    assert!(words.left() > 110.0);
    let (_, words) = lay(TitleBar::new("Title").height(80.0), "words");
    assert!((words.center().y - 40.0).abs() < 2.0);

    // A menu in the bar opens and does not move the window.
    let mut menu = 0;
    let at = pos2(25.0, 20.0);
    let steps = vec![[button(at, true), button(at, false)].concat(), vec![], vec![]];
    let (told, shown) = title_bar(&ctx, false, steps, |ui| {
        TitleBar::new("Title").show(ui, |ui| {
            Menu::new("File").show(ui, |ui| {
                menu += 1;
                MenuItem::new("Open").show(ui)
            })
        });
    });
    assert!(menu > 0 && told.is_empty() && find(&shown, "Open").is_some(), "{told:?}");

    let double = [button(pos2(180.0, 20.0), true), button(pos2(180.0, 20.0), false)].concat();
    let ctx = with(Theme::default());
    let only = |ui: &mut Ui| TitleBar::new("Title").buttons(&[WindowButton::Close]).resizable(false).show(ui, |_| ());
    assert!(title_bar(&ctx, false, vec![double.clone(), double], only).0.is_empty());
    let edge = vec![vec![Event::PointerMoved(pos2(300.0, 799.0))], button(pos2(300.0, 799.0), true)];
    assert!(title_bar(&ctx, false, edge, only).0.is_empty());
    let at = pos2(580.0, 20.0);
    let ctx = with(Theme::default());
    assert_eq!(title_bar(&ctx, false, vec![[button(at, true), button(at, false)].concat()], only).0, [Do::Close]);
}

#[test]
fn words_in_a_status_bar_line_up_with_buttons_and_it_shrinks_with_the_theme() {
    let ctx = with(Theme::default());
    let mut high = 0.0;
    let mut draw = |density: Density| {
        install(&ctx, Theme::default().density(density));
        let shown = window(&ctx, |ui| {
            StatusBar::new().show(ui, |ui| {
                ui.label("words");
                high = Button::new("button").show(ui).rect.height();
            });
        });
        let (words, button) = (find(&shown, "words").unwrap(), find(&shown, "button").unwrap());
        assert!((words.center().y - button.center().y).abs() < 1.5, "{words} {button}");
        800.0 - button.center().y - high / 2.0
    };
    let (below, compact) = (draw(Density::Comfortable), draw(Density::Compact));
    assert!((below - compact).abs() < 1.5, "{below} {compact}: no room is left over");
}

#[test]
fn a_grid_with_few_cells_leaves_no_empty_columns() {
    let ctx = with(Theme::default());
    let mut cells = vec![];
    for (count, columns) in [(2, 2), (4, 4), (1, 1), (9, 5)] {
        window(&ctx, |ui| {
            ui.set_max_width(500.0 + 4.0 * Theme::default().gap());
            cells.clear();
            Grid::new().min_width(100.0).show(ui, |grid| (0..count).for_each(|_| cells.push(grid.cell(|ui| ui.max_rect()))));
        });
        let right = 500.0 + 4.0 * Theme::default().gap() + cells[0].left();
        assert!((right - cells[columns - 1].right()).abs() < columns as f32, "{count}: {cells:?}");
    }
}

/// The width of a word in these fonts, once drawn with egui's symbols beside it.
fn word(ctx: &Context, fonts: Fonts) -> f32 {
    install(ctx, Theme::default().fonts(fonts));
    let shown = window(ctx, |ui| {
        ui.label("Il1 minimum");
        ui.monospace("mono ⏵");
        ui.label("☺ ⏵");
    });
    find(&shown, "Il1 minimum").unwrap().width()
}

const FONT: &[u8] = include_bytes!("../assets/fonts/PlexMono.ttf");

#[test]
fn a_font_of_your_own_is_used_also_when_the_app_already_runs() {
    let ctx = with(Theme::default());
    let before = word(&ctx, Fonts::default());
    let fonts = Fonts::load(&ctx, "Own", FONT).unwrap();
    assert_eq!((&*fonts.name, &fonts.mono), ("Own", &Fonts::default().mono));
    let own = word(&ctx, fonts.clone());
    assert!((own - before).abs() > 5.0, "{own} {before}");
    let both = fonts.load_mono(&ctx, FONT.to_vec()).unwrap();
    assert_ne!(both.mono, Fonts::default().mono);
    assert_eq!(word(&ctx, both), own);
    // Before anything is drawn, and before the theme is set.
    let ctx = Context::default();
    let fonts = Fonts::load(&ctx, "Own", FONT.to_vec()).unwrap();
    assert_eq!(word(&ctx, fonts), own);
}

#[test]
fn what_is_not_a_font_is_refused_and_never_stops_the_program() {
    let ctx = with(Theme::default());
    let mut cut = 0;
    for length in (0..400).chain((400..FONT.len()).step_by(997)) {
        cut += usize::from(Fonts::load(&ctx, format!("cut {length}"), FONT[..length].to_vec()).is_none());
    }
    assert_eq!(cut, 400 + (400..FONT.len()).step_by(997).count(), "a file that is not whole");
    for bad in [
        &b"wOF2 and more than that"[..],
        b"ttcf",
        b"ttcf\0\x01\0\0\0\0\0\x01\xff\xff\xff\xff",
        b"\0\x01\0\0\xff\xff\xff\xff\xff\xff\xff\xff",
    ] {
        assert!(Fonts::load(&ctx, "bad", bad).is_none());
    }
    // Whatever passes is drawn, also with its first tables damaged.
    for at in (0..600).step_by(7) {
        let mut damaged = FONT.to_vec();
        damaged[at] ^= 0x55;
        let ctx = with(Theme::default());
        if let Some(fonts) = Fonts::load(&ctx, "damaged", damaged) {
            install(&ctx, Theme::default().fonts(fonts));
            (0..2).for_each(|_| _ = frame(&ctx, vec![], |ui| _ = ui.label("text")));
        }
    }
}

#[test]
fn a_field_is_as_wide_as_it_is_told() {
    for style in Style::ALL {
        frame(&with(Theme::default().style(style)), vec![], |ui| {
            let r = TextInput::new(&mut String::new()).width(170.0).show(ui);
            assert_eq!(r.rect.width(), 170.0);
        });
    }
}
