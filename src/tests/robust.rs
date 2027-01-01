//! What an app may do wrong, or a user do at random, without stopping the program.

use super::*;

const ODD: [f32; 6] = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -5.0, 0.0, 1e30];

#[test]
fn odd_numbers_in_a_theme_do_not_stop_the_program() {
    let parts: [fn(&mut Theme) -> &mut f32; 13] = [
        |t| &mut t.style.corner,
        |t| &mut t.style.cut,
        |t| &mut t.style.border,
        |t| &mut t.style.shadow_strength,
        |t| &mut t.style.highlight,
        |t| &mut t.style.hover,
        |t| &mut t.style.focus,
        |t| &mut t.style.padding.x,
        |t| &mut t.style.padding.y,
        |t| &mut t.style.height,
        |t| &mut t.style.gap,
        |t| &mut t.style.card_padding,
        |t| &mut t.text_size,
    ];
    for part in parts {
        for odd in ODD {
            let mut t = Theme::new(Style::TECHNICAL, Palette::MONO_DARK);
            *part(&mut t) = odd;
            // For the app, for a section and for one component.
            let ctx = with(t.clone());
            (0..2).for_each(|_| _ = frame(&ctx, vec![], everything));
            frame(&with(Theme::default()), vec![], |ui| {
                theme_scope(ui, |_| t.clone(), everything);
                Button::new("Button").style(t.style.clone()).show(ui);
            });
        }
    }
    let mut t = Theme::default();
    (t.style.gap, t.style.highlight) = (f32::NAN, 7.0);
    frame(&with(t), vec![], |ui| assert_eq!((theme(ui).gap(), theme(ui).style.highlight), (Style::SOFT.gap, 1.0)));
}

#[test]
fn odd_widths_do_not_stop_the_program() {
    for style in Style::ALL {
        let ctx = with(Theme::new(style, Palette::MONO_DARK));
        for odd in ODD {
            let (mut text, mut n, mut on) = (String::new(), 1, true);
            let columns = [Column::new("Column").width(odd)];
            frame(&ctx, vec![], |ui| {
                TitleBar::new("Title").height(odd).show(ui, |_| ());
                Sidebar::left("side").width(odd).open(&mut on).show(ui, |_| ());
                TextInput::new(&mut text).width(odd).show(ui);
                Dropdown::new(&mut n, &[1, 2], |n| n.to_string()).width(odd).show(ui);
                Slider::new(&mut n, 0..=10).width(odd).show(ui);
                Progress::new(0.5).width(odd).show(ui);
                Progress::new(odd).ring().width(odd).show(ui);
                Spinner::new().size(odd).show(ui);
                StatusDot::new(Status::Ok).text("Text").size(odd).glow(true).pulse(true).show(ui);
                NumberInput::new(&mut n).step(odd.into()).width(odd).buttons(true).show(ui);
                RangeSlider::new(&mut 1, &mut 2, 0..=10).step(odd.into()).width(odd).show(ui);
                List::new(&mut n, &[1, 2], |n| n.to_string()).width(odd).show(ui);
                Split::columns("odd").share(odd).height(odd).show(ui, |split| split.pane(|ui| ui.label("Pane")));
                Menu::new("Menu").width(odd).show(ui, |_| ());
                Grid::new().min_width(odd).show(ui, |grid| grid.cell(|ui| ui.label("Cell")));
                Table::new(&columns).height(odd).show(ui, 100, |row| row.text("Text"));
                Dialog::new("Dialog").width(odd).show(ui);
                let actions = Actions::new(ui, [Action::new(1, "Action")]).width(odd);
                actions.open(ui);
                actions.show(ui);
            });
        }
    }
}

#[test]
fn components_can_stand_in_any_layout() {
    use egui::{Align, Layout, ScrollArea, Window};
    fn grid(ui: &mut Ui) {
        // With something beside it.
        Button::new("Button").show(ui);
        Grid::new().show(ui, |grid| (0..3).for_each(|_| grid.cell(|ui| Card::new("Cell").show(ui, |_| ()))));
    }
    let places: [fn(&mut Ui); 9] = [
        |ui| _ = ui.with_layout(Layout::right_to_left(Align::Min), grid),
        |ui| _ = ui.with_layout(Layout::right_to_left(Align::Min), everything),
        |ui| _ = ui.with_layout(Layout::bottom_up(Align::Max), everything),
        |ui| _ = ui.horizontal(everything),
        |ui| _ = ui.horizontal_wrapped(everything),
        |ui| _ = ui.vertical_centered_justified(everything),
        |ui| _ = ui.allocate_ui(egui::Vec2::ZERO, everything),
        |ui| _ = ScrollArea::both().show(ui, everything),
        |ui| _ = Window::new("Window").scroll([true, true]).show(ui.ctx(), everything),
    ];
    for style in Style::ALL {
        for place in places {
            let ctx = with(Theme::new(style.clone(), Palette::MONO_DARK));
            (0..3).for_each(|_| _ = frame(&ctx, vec![], place));
        }
    }
}

#[test]
fn random_input_does_not_stop_the_program() {
    // The same numbers in every run, so that a failure can be found again.
    let mut seed = 2_463_534_242_u32;
    let mut random = |below: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize % below
    };
    let ctx = with(Theme::default());
    for i in 0..1500 {
        let at = pos2(random(640) as f32 - 20.0, random(840) as f32 - 20.0);
        let events = match random(6) {
            0 => button(at, true),
            1 => button(at, false),
            2 => [button(at, true), button(at, false)].concat(),
            3 => key(Key::ALL[random(Key::ALL.len())]),
            4 => vec![Event::Text(["a", "é", " ", "👍"][random(4)].into())],
            _ => vec![Event::PointerGone],
        };
        if i % 50 == 0 {
            let (style, palette) = (Style::ALL[random(5)].clone(), Palette::ALL[random(8)].clone());
            install(&ctx, Theme::new(style, palette).text_size(random(48) as f32));
        }
        frame(&ctx, events, everything);
    }
}

/// Presses everywhere around `right`, where the scroll bar is, just as the contents have gone or while the bar fades out. `draw` is told
/// whether there are contents. What opens with a click is to have its button in the corner.
fn press_as_contents_go(theme: &Theme, right: f32, opens: bool, mut draw: impl FnMut(&mut Ui, bool)) {
    let corner = pos2(20.0, 20.0);
    let mut ctx = with(theme.clone());
    for (x, y) in (-18..=6).step_by(6).flat_map(|x| (3..130).step_by(9).map(move |y| (x, y))) {
        let at = pos2(right + x as f32, y as f32);
        for late in [0, 2] {
            if opens {
                // Nothing is open yet.
                ctx = with(theme.clone());
            }
            let mut run = |full, events| _ = frame(&ctx, events, |ui| draw(ui, full));
            (0..2).for_each(|_| run(true, vec![]));
            if opens {
                run(true, button(corner, true));
                run(true, button(corner, false));
            }
            (0..5).for_each(|_| run(true, vec![Event::PointerMoved(at)]));
            (0..late).for_each(|_| run(false, vec![]));
            run(false, button(at, true));
            run(false, vec![Event::PointerMoved(at + vec2(0.0, 9.0))]);
            run(false, button(at, false));
        }
    }
}

/// The usual theme, and one whose rows are lower than the handle of a scroll bar.
fn usual_and_low() -> [Theme; 2] {
    let mut low = Theme::default();
    (low.style.height, low.style.padding, low.style.gap) = (1.0, vec2(0.0, 0.0), 0.0);
    [Theme::default(), low.text_size(1.0)]
}

#[test]
fn a_table_can_lose_its_rows_while_its_scroll_bar_is_pressed() {
    for theme in usual_and_low() {
        for (width, left) in [(200.0, 0), (200.0, 1), (9.0, 0)] {
            press_as_contents_go(&theme, width, false, |ui, full| {
                ui.set_max_width(width);
                let count = if full { 500 } else { left };
                Table::new(&[Column::new("Name")]).height(100.0).show(ui, count, |row| row.text("Row"));
            });
        }
    }
}

#[test]
fn a_dropdown_can_lose_its_options_while_its_scroll_bar_is_pressed() {
    let options: Vec<u32> = (0..500).collect();
    for theme in usual_and_low() {
        for (many, left) in [(false, 0), (true, 0)] {
            press_as_contents_go(&theme, 200.0, true, |ui, full| {
                let options = &options[..if full { options.len() } else { left }];
                let (mut one, mut several) = (0, vec![]);
                let name = |n: &u32| n.to_string();
                let dropdown = if many { Dropdown::many(&mut several, options, name) } else { Dropdown::new(&mut one, options, name) };
                dropdown.width(200.0).show(ui);
            });
        }
    }
}

/// Enough lines to scroll, or none.
fn lines(ui: &mut Ui, full: bool) {
    (0..if full { 120 } else { 0 }).for_each(|i| _ = ui.label(i.to_string()));
}

#[test]
fn a_dialog_can_lose_its_contents_while_its_scroll_bar_is_pressed() {
    press_as_contents_go(&Theme::default(), 500.0, false, |ui, full| _ = Dialog::new("Title").show_with(ui, |ui| lines(ui, full)));
}

#[test]
fn a_popover_can_lose_its_contents_while_its_scroll_bar_is_pressed() {
    press_as_contents_go(&Theme::default(), 218.0, true, |ui, full| {
        let r = Button::new("Open").show(ui);
        popover(ui, &r, |ui| {
            // As wide without its lines, so that the bar stays where it is.
            ui.set_width(200.0);
            lines(ui, full);
        });
    });
}
