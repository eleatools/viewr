//! Dialogs and notices.

use super::*;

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
fn a_key_that_stays_down_does_not_answer_a_dialog() {
    for held in [Key::Enter, Key::Escape] {
        let ctx = with(Theme::default());
        let down = &key(held)[..1];
        frame(&ctx, down.to_vec(), |_| ());
        let mut answer = None;
        let mut run = |events| {
            frame(&ctx, events, |ui| answer = answer.or(Dialog::new("Send?").cancel("Cancel").show(ui)));
            answer
        };
        for _ in 0..5 {
            assert_eq!(run(down.to_vec()), None);
        }
        run(key(held)[1..].to_vec());
        assert!(run(key(held)).is_some(), "pressed again, it does");
    }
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
