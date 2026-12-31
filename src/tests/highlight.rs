//! Text with parts of it marked.

use super::*;
use egui::{Label, RichText, TextFormat, text::LayoutJob};
use std::{ops::Range, sync::Arc};

/// The text that was drawn.
fn job(shapes: &[ClippedShape]) -> Arc<LayoutJob> {
    let mut all = shapes.iter().filter_map(|s| if let Shape::Text(t) = &s.shape { Some(t.galley.job.clone()) } else { None });
    let job = all.next().expect("a text");
    assert!(all.next().is_none(), "one text");
    job
}

/// The pieces of the text that look different, and whether each is marked. Together they are the whole text.
fn pieces(job: &LayoutJob) -> Vec<(&str, bool, &TextFormat)> {
    let mut at = 0;
    let all = job.sections.iter().map(|s| {
        assert_eq!(s.byte_range.start.0, at, "nothing left out or twice");
        at = s.byte_range.end.0;
        (&job.text[s.byte_range.start.0..at], !s.format.underline.is_empty(), &s.format)
    });
    let all = all.collect();
    assert_eq!(at, job.text.len());
    all
}

/// What is marked of this text, drawn in a window.
fn marked(text: &str, parts: Vec<Range<usize>>) -> Vec<String> {
    let shapes = frame(&with(Theme::default()), vec![], |ui| _ = Highlight::new(text, parts.clone()).show(ui));
    let job = job(&shapes);
    assert_eq!(job.text, text);
    pieces(&job).into_iter().filter(|p| p.1).map(|p| p.0.to_owned()).collect()
}

#[test]
fn parts_are_marked_whatever_their_order_and_the_text_stays_whole() {
    assert_eq!(marked("one two three", vec![4..7]), ["two"]);
    assert_eq!(marked("one two three", vec![8..13, 0..3]), ["one", "three"], "at both ends, in any order");
    assert_eq!(marked("one two three", vec![0..13]), ["one two three"]);
    assert_eq!(marked("one two three", vec![]), [""; 0]);
    assert_eq!(marked("one two three", vec![0..5, 2..4, 5..7]), ["one two"], "those that meet are one");
    assert_eq!(marked("one\ntwo", vec![2..5]), ["e\nt"], "over the end of a line");
}

#[test]
#[allow(clippy::reversed_empty_ranges)]
fn parts_that_are_not_in_the_text_do_not_stop_the_program() {
    assert_eq!(marked("été 👍", vec![1..2]), ["é"], "a part of a character is all of it");
    assert_eq!(marked("été 👍", vec![7..8]), ["👍"]);
    assert_eq!(marked("one", vec![2..99, usize::MAX - 1..usize::MAX, 3..4]), ["e"]);
    assert_eq!(marked("one", vec![1..1, 2..1, 0..0]), [""; 0]);
    assert_eq!(marked("", vec![0..1, 0..0]), [""; 0]);
}

#[test]
fn marks_take_no_room() {
    let ctx = with(Theme::default());
    for text in ["", "one", &"Several words, on more than one line. ".repeat(12)] {
        frame(&ctx, vec![], |ui| {
            let label = ui.add(Label::new(text)).rect.size();
            for truncate in [false, true] {
                let highlight = Highlight::new(text, [0..3, 9..12]);
                let size = if truncate { highlight.truncate() } else { highlight }.show(ui).rect.size();
                let expected = if truncate { ui.add(Label::new(text).truncate()).rect.size() } else { label };
                assert!((size - expected).length() < 1.0, "{size} {expected}");
            }
        });
    }
}

#[test]
fn text_keeps_the_look_it_has() {
    let ctx = with(Theme::default());
    let shapes = frame(&ctx, vec![], |ui| {
        Highlight::new(RichText::new("one two").size(30.0).monospace().color(Color32::RED), [4..7]).show(ui);
    });
    for (piece, marked, format) in pieces(&job(&shapes)) {
        assert_eq!(marked, piece == "two");
        assert_eq!((format.font_id.size, &format.font_id.family, format.color), (30.0, &Theme::default().fonts.mono, Color32::RED));
    }
    // A part that goes over two colours, as in code.
    let mut code = LayoutJob::default();
    for (text, color) in [("let ", Color32::RED), ("name", Color32::GREEN), (" = 1", Color32::BLUE)] {
        code.append(text, 0.0, TextFormat { color, ..Default::default() });
    }
    code.sections[0].leading_space = 20.0;
    let shapes = frame(&ctx, vec![], |ui| _ = Highlight::new(code.clone(), [2..6]).show(ui));
    let job = job(&shapes);
    let drawn: Vec<_> = pieces(&job).into_iter().map(|(text, marked, format)| (text, marked, format.color)).collect();
    let (red, green, blue) = (Color32::RED, Color32::GREEN, Color32::BLUE);
    assert_eq!(drawn, [("le", false, red), ("t ", true, red), ("na", true, green), ("me", false, green), (" = 1", false, blue)]);
    let spaces: Vec<f32> = job.sections.iter().map(|s| s.leading_space).collect();
    assert_eq!(spaces, [20.0, 0.0, 0.0, 0.0, 0.0]);
}

#[test]
fn marks_have_the_accent_of_the_section_or_their_own() {
    let ctx = with(Theme::default());
    let line = |draw: fn(&mut Ui)| {
        let job = job(&frame(&ctx, vec![], draw));
        let format = pieces(&job)[0].2.clone();
        assert_eq!(format.background, format.underline.color.gamma_multiply(Theme::default().style.highlight));
        format.underline.color
    };
    assert_eq!(line(|ui| _ = Highlight::new("one", [0..1]).show(ui)), Theme::default().palette.accent);
    assert_eq!(line(|ui| _ = Highlight::new("one", [0..1]).accent(Color32::RED).show(ui)), Color32::RED);
    let section = |ui: &mut Ui| _ = theme_scope(ui, |t| t.accent(Color32::GREEN), |ui| Highlight::new("one", [0..1]).show(ui));
    assert_eq!(line(section), Color32::GREEN);
}

#[test]
fn in_a_cell_it_stays_on_one_line_and_a_click_on_it_selects_the_row() {
    let ctx = with(Theme::default());
    let mut chosen = None;
    let mut run = |events| {
        let mut rect = Rect::NOTHING;
        frame(&ctx, events, |ui| {
            Table::new(&[Column::new("Text").width(120.0)]).select(&mut chosen).show(ui, 1, |row| {
                rect = row.cell(|ui| Highlight::new("Words that do not fit in this cell", [0..5]).truncate().show(ui)).rect;
            });
        });
        (rect, chosen)
    };
    run(vec![]);
    let (rect, _) = run(vec![]);
    assert!(rect.width() <= 120.0 && rect.height() < 2.0 * Theme::default().text_size, "{rect}");
    run(button(rect.center(), true));
    run(button(rect.center(), false));
    assert_eq!(run(vec![]).1, Some(0));
}

#[test]
fn an_ellipsis_is_marked_when_it_hides_a_part_that_is() {
    let ctx = with(Theme::default());
    let text = "abcdefghij".repeat(4);
    frame(&ctx, vec![], |ui| {
        let line = |parts: Vec<Range<usize>>, width| Highlight::new(text.as_str(), parts).layout(ui, width);
        for width in [0.0, 5.0, 60.0, 150.0] {
            let plain = line(vec![], width);
            let seen = plain.rows[0].char_count_excluding_newline().0 - 1;
            assert!(plain.elided && seen < 30, "{seen} in {width}");
            // Hidden, cut, over all, up to the last one seen, none, and with another before.
            let all = [vec![35..38], vec![seen..seen + 1], vec![0..40], vec![0..seen], vec![], vec![0..1, 35..38]];
            for (parts, marks) in all.into_iter().zip([true, true, true, false, false, true]) {
                let line = line(parts.clone(), width);
                let (row, accent) = (&line.rows[0].row, theme(ui).palette.accent);
                // Where the line under the marked parts is drawn.
                let under: Vec<f32> = row.visuals.mesh.vertices.iter().filter(|v| v.color == accent).map(|v| v.pos.x).collect();
                let glyphs = &row.glyphs;
                for (at, glyph) in glyphs.iter().enumerate() {
                    let middle = glyph.pos.x + glyph.advance_width / 2.0;
                    let marked = under.chunks(4).any(|line| line.iter().any(|x| *x < middle) && line.iter().any(|x| *x > middle));
                    let expected = if at == seen { marks } else { parts.iter().any(|part| part.contains(&at)) };
                    assert_eq!(marked, expected, "{parts:?} in {width}, at {at} of {seen}");
                }
                assert_eq!(glyphs.last().unwrap().chr, '…');
                // Not even the ellipsis fits in the narrowest. Letters of another look can stand a little further apart.
                let room = width.max(plain.size().x) + 1.0;
                assert!(line.elided && line.size().x <= room, "{} in {width}, {}", line.size(), plain.size());
            }
        }
        let whole = line(vec![35..38], 1000.0);
        assert_eq!((whole.elided, whole.text()), (false, text.as_str()), "all of it fits");
        // Characters of several bytes, more than one line, no text, and widths that cannot be.
        for text in ["été 👍 ".repeat(20).as_str(), "one\ntwo\nthree", ""] {
            for width in [f32::NAN, f32::INFINITY, -5.0, 0.0, 30.0] {
                Highlight::new(text, [4..usize::MAX]).layout(ui, width);
            }
        }
    });
}

#[test]
fn text_laid_out_for_a_component_of_ones_own_has_its_theme() {
    let ctx = with(Theme::default());
    frame(&ctx, vec![], |ui| {
        let line = Highlight::new("one", [0..1]).accent(Color32::RED).layout(ui, 100.0);
        assert_eq!(pieces(&line.job)[0].2.underline.color, Color32::RED);
        theme_scope(
            ui,
            |t| t.accent(Color32::GREEN),
            |ui| {
                let line = Highlight::new("one", [0..1]).layout(ui, 100.0);
                assert_eq!(pieces(&line.job)[0].2.underline.color, Color32::GREEN);
            },
        );
    });
}

#[test]
fn text_from_right_to_left_keeps_to_the_width() {
    let ctx = with(Theme::default());
    for text in ["المرفأ مغلق اليوم بسبب الرياح القوية", "שלום abc 👍 עולם גדול ויפה מאוד", "·م·م·…مiW·éم··👍 wide words after it"]
    {
        frame(&ctx, vec![], |ui| {
            for width in [20.0, 60.0, 90.0, 130.0] {
                for parts in [vec![], vec![0..9], vec![20..text.len()], vec![0..text.len()]] {
                    let line = Highlight::new(text, parts.clone()).layout(ui, width);
                    assert!(line.elided && line.size().x <= width + 1.0, "{} in {width}: {text} {parts:?}", line.size().x);
                }
            }
        });
    }
}

#[test]
fn random_text_and_parts_do_not_stop_the_program() {
    // The same numbers in every run, so that a failure can be found again.
    let mut seed = 2_463_534_242_u32;
    let mut random = |below: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize % below
    };
    let chars: Vec<char> = "aW \n\t\0é👍\u{200D}\u{301}\u{202E}\u{AD}م你·…\u{FFFF}".chars().collect();
    let widths = [f32::NAN, f32::INFINITY, -1.0, 0.0, 0.3, 20.0, 90.0, 300.0];
    let ctx = with(Theme::default());
    for _ in 0..2000 {
        let text: String = (0..random(80)).map(|_| chars[random(chars.len())]).collect();
        let parts: Vec<_> = (0..random(5)).map(|_| random(text.len() + 4)..random(text.len() + 4)).collect();
        let width = widths[random(widths.len())];
        frame(&ctx, vec![], |ui| {
            let highlight = Highlight::new(text.as_str(), parts.clone());
            let line = highlight.clone().layout(ui, width);
            pieces(&line.job);
            assert_eq!(visible_text(line.text()), line.text());
            assert!(width.is_nan() || width < 20.0 || line.size().x < width + 2.0, "{} in {width}: {text:?} {parts:?}", line.size().x);
            highlight.clone().show(ui);
            highlight.truncate().show(ui);
        });
    }
}
