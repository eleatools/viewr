//! Buttons, fields, tabs and grids.

use super::*;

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

#[test]
fn a_field_is_as_wide_as_it_is_told() {
    for style in Style::ALL {
        frame(&with(Theme::default().style(style)), vec![], |ui| {
            let r = TextInput::new(&mut String::new()).width(170.0).show(ui);
            assert_eq!(r.rect.width(), 170.0);
        });
    }
}
