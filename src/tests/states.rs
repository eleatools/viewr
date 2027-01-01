//! What shows that something goes on, is done or is missing.

use super::*;
use std::{sync::Arc, time::Duration};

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
    let turns: [fn(&mut Ui); 5] = [
        |ui| _ = Spinner::new().show(ui),
        |ui| _ = Progress::endless().show(ui),
        |ui| _ = Progress::endless().ring().show(ui),
        |ui| _ = Button::new("Busy").busy(true).show(ui),
        |ui| _ = StatusDot::new(Status::Ok).pulse(true).show(ui),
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
        StatusDot::new(Status::Ok).text("Connected").glow(true).show(ui);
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

/// The dot that is drawn, with its corners and its colour, and the lights around it.
fn dot(ctx: &Context, draw: impl FnMut(&mut Ui)) -> (Rect, f32, Color32, Vec<Arc<egui::Mesh>>) {
    let (mut dot, mut lights) = (None, vec![]);
    for s in frame(ctx, vec![], draw) {
        match s.shape {
            Shape::Rect(r) => dot = Some((r.rect, f32::from(r.corner_radius.nw), r.fill)),
            Shape::Mesh(mesh) => lights.push(mesh),
            _ => {}
        }
    }
    let (rect, corner, fill) = dot.expect("a dot");
    (rect, corner, fill, lights)
}

#[test]
fn a_dot_has_the_colour_of_its_status_or_its_own() {
    let t = Theme::default();
    let ctx = with(t.clone());
    let color = |make: fn() -> StatusDot| dot(&ctx, |ui| _ = make().show(ui)).2;
    assert_eq!(color(|| StatusDot::new(None)), t.palette.muted);
    assert_eq!(color(|| StatusDot::new(Status::Info)), t.palette.accent);
    assert_eq!(color(|| StatusDot::new(Status::Ok)), t.palette.ok);
    assert_eq!(color(|| StatusDot::new(Some(Status::Error))), t.palette.error);
    assert_eq!(color(|| StatusDot::new(Status::Error).color(Color32::BLUE)), Color32::BLUE);
    assert_eq!(color(|| StatusDot::new(Status::Info).accent(Color32::RED)), Color32::RED);
    assert_eq!(color(|| StatusDot::new(Status::Ok).palette(Palette::TEAL_LIGHT)), Palette::TEAL_LIGHT.ok);
}

#[test]
fn a_dot_and_its_light_are_square_only_in_the_technical_style_and_stay_inside() {
    for style in Style::ALL {
        let ctx = with(Theme::new(style.clone(), Palette::MONO_DARK));
        let mut all = Rect::NOTHING;
        let (rect, corner, _, lights) =
            dot(&ctx, |ui| all = StatusDot::new(Status::Ok).text("Text").size(20.0).glow(true).pulse(true).show(ui).rect);
        assert_eq!((rect.size(), corner), (egui::Vec2::splat(20.0), if style == Style::TECHNICAL { 0.0 } else { 10.0 }), "{}", style.name);
        let [light] = &lights[..] else { panic!("one light") };
        let edge = light.calc_bounds();
        assert!(all.expand(0.01).contains_rect(edge), "{edge} in {all}");
        let corner = light.vertices.iter().any(|v| v.pos.distance(edge.min) < 0.01);
        assert_eq!(corner, style == Style::TECHNICAL, "{}", style.name);
        // Nothing moves when the light comes on.
        let mut dark = Rect::NOTHING;
        let (_, _, _, lights) = dot(&ctx, |ui| dark = StatusDot::new(Status::Ok).text("Text").size(20.0).show(ui).rect);
        assert_eq!((dark, lights.len()), (all, 0));
    }
}

#[test]
fn the_text_of_a_dot_is_as_quiet_as_the_words_around_it_and_ends_where_there_is_no_more_room() {
    let t = Theme::default();
    let ctx = with(t.clone());
    let color = |shapes: Vec<ClippedShape>| {
        let text = shapes.into_iter().find_map(|s| if let Shape::Text(text) = s.shape { Some(text.fallback_color) } else { None });
        text.expect("a text")
    };
    let draw = |ui: &mut Ui| _ = StatusDot::new(Status::Ok).text("Connected").show(ui);
    assert_eq!(color(frame(&ctx, vec![], draw)), t.palette.text);
    assert_eq!(color(frame(&ctx, vec![], |ui| StatusBar::new().show(ui, draw))), t.palette.muted);
    let own = |ui: &mut Ui| _ = StatusDot::new(Status::Info).text("Connected").accent(Color32::RED).show(ui);
    assert_eq!(color(frame(&ctx, vec![], |ui| StatusBar::new().show(ui, own))), t.palette.muted);
    frame(&ctx, vec![], |ui| {
        ui.set_max_width(90.0);
        let rect = StatusDot::new(Status::Ok).text("Connected to a server far away\n").show(ui).rect;
        assert!(rect.width() <= 91.0 && rect.height() < 2.0 * t.text_size, "{rect}");
    });
}

#[test]
fn the_light_of_a_dot_that_pulses_comes_and_goes() {
    let ctx = with(Theme::default());
    let light = |time: f64, make: fn() -> StatusDot| {
        let mut out = ctx.run_ui(RawInput { time: Some(time), ..Default::default() }, |ui| _ = make().show(ui));
        out.textures_delta.clear();
        let middle = |s: &ClippedShape| if let Shape::Mesh(mesh) = &s.shape { Some(mesh.vertices[0].color.a()) } else { None };
        out.shapes.iter().find_map(middle).expect("a light")
    };
    let glow = light(0.0, || StatusDot::new(Status::Ok).glow(true));
    for pulse in [|| StatusDot::new(Status::Ok).pulse(true), || StatusDot::new(Status::Ok).glow(true).pulse(true)] {
        let all: Vec<u8> = (0..200).map(|i| light(f64::from(i) / 50.0, pulse)).collect();
        let (least, most) = (*all.iter().min().unwrap(), *all.iter().max().unwrap());
        assert!(least <= 1 && most.abs_diff(glow) <= 1, "from {least} to {most}, a glow is {glow}");
        assert!(all.windows(2).all(|two| two[0].abs_diff(two[1]) < 10), "without a jump: {all:?}");
    }
}
