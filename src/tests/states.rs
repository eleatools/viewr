//! What shows that something goes on, is done or is missing.

use super::*;
use std::time::Duration;

/// How soon the app is drawn again by itself, after things have settled.
fn wakes(draw: impl Fn(&mut Ui)) -> Duration {
    let ctx = with(Theme::default());
    let mut soonest = Duration::MAX;
    for i in 0..30 {
        let screen = Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 800.0)));
        let input = RawInput { screen_rect: screen, time: Some(f64::from(i)), ..Default::default() };
        let mut out = ctx.run_ui(input, &draw);
        out.textures_delta.clear();
        soonest = out.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
    }
    soonest
}

#[test]
fn only_what_turns_and_can_be_seen_has_the_app_drawn_again() {
    let far = |ui: &mut Ui, draw: fn(&mut Ui)| {
        egui::ScrollArea::vertical().max_height(100.0).show(ui, |ui| {
            ui.add_space(5000.0);
            draw(ui);
        });
    };
    let turns: [fn(&mut Ui); 4] = [
        |ui| _ = Spinner::new().show(ui),
        |ui| _ = Progress::endless().show(ui),
        |ui| _ = Progress::endless().ring().show(ui),
        |ui| _ = Button::new("Busy").busy(true).show(ui),
    ];
    for draw in turns {
        let soon = wakes(draw);
        assert!(soon > Duration::from_millis(15) && soon < Duration::from_millis(200), "{soon:?}");
        assert_eq!(wakes(|ui| far(ui, draw)), Duration::MAX, "out of sight");
    }
    let rests = |ui: &mut Ui| {
        Progress::new(0.5).show(ui);
        Progress::new(0.5).ring().text("50 %").show(ui);
        Button::new("Pressed").icon("★").pressed(true).show(ui);
        Badge::new("1").show(ui);
        Banner::new(Status::Info, "Message").action("Do").show(ui);
        EmptyState::new("Nothing").show(ui);
        List::new(&mut 1, &[1, 2], |n| n.to_string()).show(ui);
        RangeSlider::new(&mut 1, &mut 2, 0..=9).show(ui);
        NumberInput::new(&mut 1).show(ui);
        TextInput::new(&mut String::from("x")).lines(3).show(ui);
        Collapsible::new("Open").starts_open().show(ui, |ui| ui.label("Inside"));
        Split::columns("rests").height(90.0).show(ui, |split| split.pane(|ui| ui.label("Pane")));
    };
    assert_eq!(wakes(rests), Duration::MAX, "nothing moves");
    assert_eq!(wakes(|ui| Page::new().pattern(Pattern::Dots).show(ui, |_| ())), Duration::MAX);
}

#[test]
fn a_busy_button_keeps_its_size_and_takes_no_clicks() {
    let ctx = with(Theme::default());
    let run = |events, busy| {
        let mut out = (Rect::NOTHING, false);
        frame(&ctx, events, |ui| {
            let r = Button::new("Save").primary().busy(busy).show(ui);
            out = (r.rect, r.clicked());
        });
        out
    };
    let (rect, _) = run(vec![], false);
    for (busy, clicks) in [(true, false), (false, true)] {
        run(vec![], busy);
        run(button(rect.center(), true), busy);
        assert_eq!(run(button(rect.center(), false), busy), (rect, clicks));
    }
}

#[test]
fn a_button_with_only_an_icon_is_square_and_says_its_name() {
    let ctx = with(Theme::default());
    let mut at = Rect::NOTHING;
    let mut shown = vec![];
    for i in 0..10 {
        let screen = Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 800.0)));
        let events = if i == 3 { vec![Event::PointerMoved(at.center())] } else { vec![] };
        let mut out = ctx.run_ui(RawInput { screen_rect: screen, time: Some(f64::from(i)), events, ..Default::default() }, |ui| {
            at = Button::new("Bold").icon("B").only_icon().show(ui).rect;
        });
        out.textures_delta.clear();
        shown.push(texts(&out.shapes));
    }
    assert_eq!(at.width(), at.height());
    assert!(find(&shown[2], "B").is_some() && find(&shown[2], "Bold").is_none());
    assert!(find(&shown[9], "Bold").is_some(), "as a tooltip");
}

#[test]
fn a_banner_is_sent_away_and_puts_its_button_below_when_there_is_no_room() {
    let ctx = with(Theme::default());
    let mut open = true;
    let mut run = |events, width: f32| {
        let (mut pressed, mut bottom) = (false, 0.0);
        let shapes = frame(&ctx, events, |ui| {
            ui.set_max_width(width);
            pressed = Banner::new(Status::Error, "No connection").open(&mut open).action("Try again").show(ui);
            bottom = ui.cursor().top();
        });
        (pressed, bottom, texts(&shapes))
    };
    run(vec![], 500.0);
    let (_, wide, shown) = run(vec![], 500.0);
    let action = find(&shown, "Try again").unwrap();
    assert!((action.center().y - find(&shown, "No connection").unwrap().center().y).abs() < 2.0);
    run(button(action.center(), true), 500.0);
    assert!(run(button(action.center(), false), 500.0).0);
    let (_, narrow, shown) = run(vec![], 220.0);
    assert!(narrow > wide && find(&shown, "Try again").unwrap().top() > find(&shown, "No connection").unwrap().bottom());
    let cross = pos2(8.0 + 500.0 - 14.0 - 10.0, action.center().y);
    run(vec![], 500.0);
    run(button(cross, true), 500.0);
    run(button(cross, false), 500.0);
    let (_, _, shown) = run(vec![], 500.0);
    assert!(shown.is_empty() && !open, "{shown:?}");
}

#[test]
fn the_action_of_a_notice_is_told_once() {
    let ctx = with(Theme::default());
    let run = |events, send: bool| {
        let mut chosen = false;
        let shapes = frame(&ctx, events, |ui| {
            if send {
                Notice::new(Status::Ok, "Deleted").action("undo", "Undo").send(ui.ctx());
            }
            assert!(!Notice::chosen(ui.ctx(), "other"));
            chosen |= Notice::chosen(ui.ctx(), "undo");
            show_notices(ui);
        });
        (chosen, texts(&shapes))
    };
    run(vec![], true);
    let (_, shown) = run(vec![], false);
    let at = find(&shown, "Undo").unwrap().center();
    run(button(at, true), false);
    run(button(at, false), false);
    let (chosen, shown) = run(vec![], false);
    assert!(chosen && find(&shown, "Deleted").is_none());
    assert!(!run(vec![], false).0, "only once");
}

#[test]
fn an_empty_state_stands_in_the_middle() {
    let ctx = with(Theme::default());
    let shown = window(&ctx, |ui| {
        ui.set_max_width(400.0);
        assert!(!EmptyState::new("Nothing yet").text("Make one").icon("★").action("New").show(ui));
    });
    let middle = find(&shown, "Nothing yet").unwrap().center().x;
    for text in ["★", "Make one", "New"] {
        assert!((find(&shown, text).unwrap().center().x - middle).abs() < 2.0, "{text}");
    }
}

#[test]
fn a_copy_button_copies_and_says_so_for_a_moment() {
    let ctx = with(Theme::default());
    let run = |time: f64, events: Vec<Event>| {
        let input = RawInput {
            time: Some(time),
            events,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(200.0, 200.0))),
            ..Default::default()
        };
        let (mut at, mut done) = (Pos2::ZERO, false);
        let mut out = ctx.run_ui(input, |ui| {
            let id = ui.next_auto_id().with("viewr.copied");
            at = CopyButton::new("the text").show(ui).rect.center();
            done = ui.data(|d| d.get_temp::<f64>(id)).is_some_and(|at| time - at < 2.0);
        });
        out.textures_delta.clear();
        let copied = out.platform_output.commands.iter().any(|c| matches!(c, egui::OutputCommand::CopyText(t) if t == "the text"));
        (at, copied, done)
    };
    run(0.0, vec![]);
    let (at, copied, done) = run(0.1, vec![]);
    assert!(!copied && !done);
    run(0.2, button(at, true));
    assert!(run(0.3, button(at, false)).1, "copied");
    let (after, copied, done) = run(1.0, vec![]);
    assert!(!copied && done && after == at, "once, and in the same place");
    assert!(!run(3.0, vec![]).2);
}
