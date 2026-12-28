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
    });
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
    frame(&with(Theme::default().fonts(Fonts::inter())), vec![], everything);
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
            check(format!("{name} shortcut in a list"), p.muted, p.raised);
            check(format!("{name} hint in a field"), p.muted, card.blend(p.text.gamma_multiply(0.07)));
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
