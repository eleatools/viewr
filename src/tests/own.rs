//! What components of an app's own are drawn with, and text from outside.

use super::*;
use egui::{Sense, Stroke, Vec2};
use std::time::{Duration, Instant};

/// What would not be seen, or would turn the text around, one of each kind.
const UNSEEN: [char; 12] =
    ['\n', '\r', '\0', '\u{85}', '\u{AD}', '\u{61C}', '\u{200B}', '\u{202E}', '\u{2066}', '\u{FEFF}', '\u{FFF9}', '\u{E0041}'];

#[test]
fn characters_that_would_not_be_seen_are_marked_and_others_stay() {
    for c in UNSEEN {
        assert_eq!(visible_text(&format!("é{c}👍")), "é·👍", "{c:?}");
    }
    for text in ["", "Zoë, 你好 ✓", "👩\u{200D}🚀 ❤\u{FE0F}", "می\u{200C}خواهم", "…·"] {
        assert!(matches!(visible_text(text), std::borrow::Cow::Borrowed(t) if t == text), "{text}");
    }
}

#[test]
fn text_on_one_line_hides_nothing() {
    let ctx = with(Theme::default());
    let (mut name, text) = ("a\u{202E}b", "a\u{202E}b".to_owned());
    let shapes = frame(&ctx, vec![], |ui| {
        Table::new(&[Column::new("Column")]).show(ui, 1, |row| row.text(&text));
        let options = [name];
        List::new(&mut name, &options, |n| n.to_string()).show(ui);
        Dropdown::new(&mut name, &options, |n| n.to_string()).show(ui);
        Tabs::new(&mut name, &options, |n| n.to_string()).show(ui);
        Highlight::new(&text, [0..1]).truncate().show(ui);
    });
    let drawn = texts(&shapes);
    assert_eq!(drawn.iter().filter(|(t, _)| t == "a·b").count(), 5, "{drawn:?}");
    assert!(drawn.iter().all(|(t, _)| !t.contains('\u{202E}')));
}

#[test]
fn marked_parts_stay_in_place_beside_characters_that_would_not_be_seen() {
    let ctx = with(Theme::default());
    frame(&ctx, vec![], |ui| {
        for c in UNSEEN {
            // Before, inside and after the part, which is one more than the text around it in two colours.
            let text = format!("{c}one{c}{c}two{c}");
            let from = text.find("ne").unwrap();
            let to = text.find("wo").unwrap();
            let mut job = egui::text::LayoutJob::default();
            for (part, color) in [(&text[..from], Color32::RED), (&text[from..], Color32::GREEN)] {
                job.append(part, 0.0, egui::TextFormat { color, ..Default::default() });
            }
            let line = Highlight::new(job, [from..to]).layout(ui, 500.0);
            let drawn = line
                .job
                .sections
                .iter()
                .map(|s| (&line.job.text[s.byte_range.start.0..s.byte_range.end.0], s.format.color, !s.format.underline.is_empty()));
            let expected = [("·o", Color32::RED, false), ("ne··t", Color32::GREEN, true), ("wo·", Color32::GREEN, false)];
            assert_eq!(drawn.collect::<Vec<_>>(), expected, "{c:?}");
        }
    });
}

#[test]
fn very_long_text_is_drawn_as_far_as_it_is_seen() {
    let ctx = with(Theme::default());
    let long = "word ".repeat(2_000_000);
    let last = long.len() - 5..long.len();
    let mut draw = |ui: &mut Ui| {
        let start = Instant::now();
        Table::new(&[Column::new("Column")]).show(ui, 1, |row| row.text(&*long));
        let line = Highlight::new(long.as_str(), [last.clone()]).layout(ui, 300.0);
        // Far less than laying it out takes.
        assert!(start.elapsed() < Duration::from_secs(2), "{:?}", start.elapsed());
        assert!(line.elided && line.text().len() < 2000 && line.size().x <= 300.0);
        assert!(!line.job.sections.last().unwrap().format.underline.is_empty(), "the ellipsis hides a marked part");
    };
    let shapes = frame(&ctx, vec![], &mut draw);
    assert!(texts(&shapes).iter().any(|(t, r)| t.starts_with("word") && r.width() > 500.0), "it fills the cell");
    // Characters without a width, of which any number fit.
    frame(&ctx, vec![], |ui| {
        let line = Highlight::new("e".to_owned() + &"\u{301}".repeat(5000), []).layout(ui, 50.0);
        assert!(line.text().ends_with('…'), "it says that there is more");
    });
}

#[test]
fn a_row_of_ones_own_looks_like_that_of_a_table() {
    let flat = |shape: Shape| {
        fn walk(shape: Shape, out: &mut Vec<Shape>) {
            match shape {
                Shape::Vec(all) => all.into_iter().for_each(|s| walk(s, out)),
                Shape::Noop => {}
                shape => out.push(shape),
            }
        }
        let mut out = vec![];
        walk(shape, &mut out);
        out
    };
    for style in Style::ALL {
        let t = Theme::new(style, Palette::TEAL_DARK);
        let ctx = with(t.clone());
        let mut rects = [Rect::NOTHING; 3];
        let mut chosen = Some(1);
        let mut run = |events| {
            frame(&ctx, events, |ui| {
                Table::new(&[Column::new("Column")]).select(&mut chosen).show(ui, 3, |row| {
                    let cell = row.cell(|ui| ui.max_rect());
                    rects[row.index()] = cell;
                });
            })
        };
        run(vec![]);
        let shapes = run(vec![]);
        let drawn: Vec<Shape> = shapes.into_iter().flat_map(|s| flat(s.shape)).collect();
        for (i, cell) in rects.into_iter().enumerate() {
            let row = Rect::from_x_y_ranges(0.0..=600.0, cell.y_range());
            for shape in flat(t.row(row, i, chosen == Some(i), false)) {
                let same = |other: &&Shape| {
                    let (a, b) = (shape.visual_bounding_rect(), other.visual_bounding_rect());
                    std::mem::discriminant(&shape) == std::mem::discriminant(*other) && (a.center().y - b.center().y).abs() < 1.5
                };
                assert!(drawn.iter().any(|other| same(&other)), "{} row {i}: {shape:?}", t.style.name);
            }
        }
        // Each state can be told from the others, and nothing is drawn for a plain row in between.
        let rect = Rect::from_min_size(Pos2::ZERO, vec2(100.0, 30.0));
        let looks =
            [(false, false), (false, true), (true, false)].map(|(chosen, over)| format!("{:?}", flat(t.row(rect, 0, chosen, over))));
        assert!(looks[0] != looks[1] && looks[1] != looks[2] && looks[0] != looks[2], "{}", t.style.name);
    }
}

#[test]
fn odd_places_and_sizes_do_not_stop_the_program() {
    let odd = [f32::NAN, f32::INFINITY, -5.0, 0.0, 1e30];
    let ctx = with(Theme::default());
    let mut out = ctx.run_ui(RawInput::default(), |ui| {
        let t = theme(ui);
        assert_eq!((t.scaled(10.0), t.ring().color), (10.0, t.palette.accent));
        ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
        for size in odd {
            for status in [Status::Info, Status::Ok, Status::Warn, Status::Error] {
                ui.painter().add(status.symbol(pos2(20.0, 20.0), size, status.color(&t)));
            }
        }
        for size in [-5.0, 0.0, 1e6] {
            let rect = Rect::from_min_size(Pos2::ZERO, Vec2::splat(size));
            ui.painter().add(t.row(rect, usize::MAX, true, true));
            ui.painter().add(t.surface(rect, size, Color32::RED, Stroke::new(1.0, Color32::RED)));
        }
    });
    let shapes = std::mem::take(&mut out.shapes);
    out.textures_delta.clear();
    ctx.tessellate(shapes, 1.0);
    let big = Theme::default().text_size(27.0);
    assert_eq!(big.scaled(10.0), 20.0, "with the text");
}

#[test]
fn a_component_of_ones_own_can_have_its_own_look() {
    let app = Theme::new(Style::SOFT, Palette::TEAL_DARK);
    let ctx = with(app.clone());
    let mut over = Overrides::default();
    (over.style, over.palette, over.accent) = (Some(Style::TECHNICAL), Some(Palette::BRICK_DARK), Some(Color32::GOLD));
    frame(&ctx, vec![], |ui| {
        let is_own = |t: &Theme| {
            assert_eq!(
                (&t.style.name, &t.palette.name, t.palette.accent),
                (&Style::TECHNICAL.name, &Palette::BRICK_DARK.name, Color32::GOLD)
            );
        };
        over.clone().alone(ui, |_, t| is_own(t));
        over.clone().section(ui, |ui, t| {
            is_own(t);
            is_own(&theme(ui));
        });
        // Neither changes what is around it, and without changes the theme is the same one.
        assert_eq!(theme(ui).palette, app.palette);
        let around = theme(ui);
        Overrides::default().alone(ui, |_, t| assert!(std::sync::Arc::ptr_eq(t, &around)));
        Overrides::default().section(ui, |_, t| assert!(std::sync::Arc::ptr_eq(t, &around)));
    });
    assert_eq!(app.small_font().family, app.text_font().family);
    assert!(app.small_font().size < app.text_font().size);
}
