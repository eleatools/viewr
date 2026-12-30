//! The parts of a window.

use super::*;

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
fn bars_inside_a_part_of_the_window_leave_the_notices_alone() {
    let ctx = with(Theme::default());
    let mut bar = Rect::NOTHING;
    let shown = window(&ctx, |ui| {
        ui.scope_builder(egui::UiBuilder::new().max_rect(Rect::from_min_size(pos2(50.0, 100.0), vec2(400.0, 300.0))), |ui| {
            MenuBar::new().docked().show(ui, |ui| ui.label("menu"));
            StatusBar::new().show(ui, |ui| bar = ui.label("status").rect);
        });
        notify(ui.ctx(), Status::Ok, "notice");
        show_notices(ui);
    });
    assert!(bar.bottom() < 410.0, "{bar}");
    assert!(find(&shown, "notice").unwrap().bottom() > 700.0, "at the edge of the window");
}
