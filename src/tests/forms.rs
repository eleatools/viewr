//! What a form is made of.

use super::*;

fn click(at: Pos2) -> [Vec<Event>; 2] {
    [button(at, true), button(at, false)]
}

fn typed(text: &str) -> Vec<Event> {
    vec![Event::Text(text.into())]
}

#[test]
fn the_name_of_a_field_gives_it_the_keyboard() {
    let ctx = with(Theme::default());
    let mut text = String::new();
    let mut run = |events| {
        frame(&ctx, events, |ui| {
            Button::new("Before").show(ui);
            FormField::new("Name").help("Help").show(ui, |ui| TextInput::new(&mut text).show(ui));
        })
    };
    let at = place(&run(vec![]), "Name");
    click(at).into_iter().for_each(|e| _ = run(e));
    run(vec![]);
    run(typed("Zeno"));
    assert_eq!(text, "Zeno");
}

#[test]
fn what_is_wrong_takes_the_place_of_the_help_and_marks_the_field() {
    let edge = |error: Option<&str>| {
        let ctx = with(Theme::default());
        let mut shown = vec![];
        for _ in 0..2 {
            shown = frame(&ctx, vec![], |ui| {
                FormField::new("Name").help("Help").error(error).show(ui, |ui| NumberInput::new(&mut 1).show(ui));
            });
        }
        let red = format!("{:?}", Theme::default().palette.error);
        let marks = shown.iter().filter(|s| !matches!(s.shape, Shape::Text(_)) && format!("{s:?}").contains(&red)).count();
        (find(&texts(&shown), "Help").is_some(), find(&texts(&shown), "Bad").is_some(), marks > 0)
    };
    assert_eq!(edge(None), (true, false, false));
    assert_eq!(edge(Some("Bad")), (false, true, true));
}

#[test]
fn a_field_is_emptied_and_shows_a_password_with_the_buttons_at_its_end() {
    let ctx = with(Theme::default());
    let mut text = String::from("secret");
    let mut changed = 0;
    let mut run = |events, clear: bool| {
        let mut rect = Rect::NOTHING;
        let shapes = frame(&ctx, events, |ui| {
            let field = TextInput::new(&mut text).width(200.0);
            let r = if clear { field.clear("Clear") } else { field.reveal("Show") }.show(ui);
            changed += u32::from(r.changed());
            rect = r.rect;
        });
        (rect, find(&texts(&shapes), "secret").is_some())
    };
    let (rect, shown) = run(vec![], false);
    assert_eq!((rect.width(), shown), (200.0, false));
    let end = rect.right_center() - vec2(18.0, 0.0);
    click(end).into_iter().for_each(|e| _ = run(e, false));
    assert!(run(vec![], false).1, "it is shown");
    click(end).into_iter().for_each(|e| _ = run(e, false));
    assert!(!run(vec![], false).1, "and hidden again");
    run(vec![], true);
    click(end).into_iter().for_each(|e| _ = run(e, true));
    assert_eq!((text.as_str(), changed), ("", 1));
}

#[test]
fn a_field_of_several_lines_is_as_high_as_told_and_takes_enter() {
    let ctx = with(Theme::default());
    let mut text = "line\n".repeat(50);
    let mut heights = [0.0; 3];
    frame(&ctx, vec![], |ui| {
        heights = [1, 4, 8].map(|lines| {
            let mut short = String::new();
            let few = TextInput::new(&mut short).lines(lines).show(ui).rect.height();
            if lines > 1 {
                assert_eq!(TextInput::new(&mut text).lines(lines).show(ui).rect.height(), few, "however much is in it");
            }
            few
        });
    });
    assert_eq!(heights[0], Theme::default().control_height());
    assert!((heights[2] - heights[1] - 4.0 / 3.0 * (heights[1] - heights[0])).abs() < 2.0, "{heights:?}");
    let mut text = String::new();
    for events in [vec![], typed("a"), key(Key::Enter), typed("b")] {
        frame(&ctx, events, |ui| _ = TextInput::new(&mut text).lines(3).autofocus().show(ui));
    }
    assert_eq!(text, "a\nb");
}

#[test]
fn a_number_is_changed_with_keys_and_buttons_within_its_range() {
    let ctx = with(Theme::default());
    let mut n = 8;
    let mut run = |events| {
        let mut r = Rect::NOTHING;
        frame(&ctx, events, |ui| {
            let field = NumberInput::new(&mut n).range(0..=10).step(2.0).unit("kg").buttons(true).width(200.0).show(ui);
            (r, _) = (field.rect, n);
        });
        (r, n)
    };
    let (rect, _) = run(vec![]);
    assert_eq!(rect.width(), 200.0);
    let more = rect.right_center() - vec2(18.0, 0.0);
    let mut seen = vec![];
    for _ in 0..3 {
        click(more).into_iter().for_each(|e| _ = run(e));
        seen.push(run(vec![]).1);
    }
    assert_eq!(seen, [10, 10, 10]);
    run(key(Key::Tab));
    run(vec![]);
    run(key(Key::ArrowDown));
    assert_eq!(run(vec![]).1, 8);
}

#[test]
fn odd_numbers_in_a_field_are_left_as_they_are() {
    let ctx = with(Theme::default());
    let (mut nan, mut far, mut turned) = (f64::NAN, 1e300, 5.0);
    for _ in 0..3 {
        frame(&ctx, vec![], |ui| {
            NumberInput::new(&mut nan).buttons(true).show(ui);
            NumberInput::new(&mut far).range(0.0..=1.0).show(ui);
            NumberInput::new(&mut turned).range(9.0..=f64::NAN).show(ui);
        });
    }
    assert!(nan.is_nan());
    assert_eq!((far, turned), (1e300, 5.0));
}

#[test]
fn a_half_ticked_box_looks_like_neither_and_a_click_ticks_it() {
    let ctx = with(Theme::default());
    let look = |on: bool, half: bool| {
        let mut on = on;
        format!("{:?}", frame(&ctx, vec![], |ui| _ = Checkbox::new(&mut on, "").half(half).show(ui)))
    };
    look(false, false);
    assert!(look(false, true) != look(false, false) && look(false, true) != look(true, false));
    let mut on = false;
    let mut rect = Rect::NOTHING;
    frame(&ctx, vec![], |ui| rect = Checkbox::new(&mut on, "").half(true).show(ui).rect);
    for events in click(rect.center()) {
        frame(&ctx, events, |ui| _ = Checkbox::new(&mut on, "").half(true).show(ui));
    }
    assert!(on);
}

#[test]
fn a_password_that_was_shown_is_hidden_when_its_field_comes_back() {
    let ctx = with(Theme::default());
    let mut text = String::from("secret");
    let mut run = |events, there: bool| {
        let mut rect = Rect::NOTHING;
        let shapes = frame(&ctx, events, |ui| {
            if there {
                rect = TextInput::new(&mut text).reveal("Show").width(200.0).show(ui).rect;
            }
        });
        (rect, find(&texts(&shapes), "secret").is_some())
    };
    let end = run(vec![], true).0.right_center() - vec2(18.0, 0.0);
    click(end).into_iter().for_each(|e| _ = run(e, true));
    (0..5).for_each(|_| assert!(run(vec![], true).1, "it stays shown"));
    (0..2).for_each(|_| _ = run(vec![], false));
    assert!(!run(vec![], true).1);
}
