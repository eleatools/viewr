//! Text from outside.

use super::*;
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
