//! Text from outside, shown so that it hides nothing.

use std::borrow::Cow;

/// Stands for a character that would not be seen.
const MARK: char = '·';
/// What stands for the rest of a text that does not fit.
pub(super) const ELLIPSIS: char = '…';
/// The width that no character of a text is thought to be below, as a part of the size of the text.
const THINNEST: f32 = 0.1;

/// Text with a dot for each character that would break the line, or not be seen, or turn around the text beside it. Without that, a
/// file or a message can pass for another, as `photo\u{202E}gnp.exe` can for a picture.
///
/// Components do this themselves with all text that they keep on one line, such as in [`TableRow::text`](crate::TableRow::text). It is
/// for text that you draw yourself, or that you put on several lines.
///
/// ```
/// assert_eq!(viewr::visible_text("invoice\u{202E}fdp.exe"), "invoice·fdp.exe");
/// assert_eq!(viewr::visible_text("Zoë 👩‍🚀"), "Zoë 👩‍🚀");
/// ```
pub fn visible_text(text: &str) -> Cow<'_, str> {
    if text.contains(unseen) { text.replace(unseen, MARK.encode_utf8(&mut [0; 4])).into() } else { text.into() }
}

/// Characters that join others, as in emoji and Persian, are not among them.
fn unseen(c: char) -> bool {
    c.is_control()
        || matches!(c,
            '\u{AD}' | '\u{61C}' | '\u{180E}' | '\u{200B}' | '\u{200E}' | '\u{200F}' | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}' | '\u{FEFF}' | '\u{FFF9}'..='\u{FFFB}' | '\u{E0000}'..='\u{E007F}')
}

/// Where the text ends that can be seen on a line this wide, when that is not all of it. Laying out the rest of a very long text would
/// take longer than a frame.
pub(super) fn end(text: &str, size: f32, width: f32) -> Option<usize> {
    let most = (width / (size * THINNEST).max(f32::MIN_POSITIVE)).ceil() as usize;
    text.char_indices().nth(most.saturating_add(1)).map(|(at, _)| at)
}

/// The text as it is laid out on one line this wide.
pub(super) fn on_line(text: &str, size: f32, width: f32) -> Cow<'_, str> {
    match end(text, size, width) {
        Some(end) => (visible_text(&text[..end]).into_owned() + ELLIPSIS.encode_utf8(&mut [0; 4])).into(),
        None => visible_text(text),
    }
}

/// Where a place in a text is once it is made visible.
pub(super) fn moved(text: &str) -> impl Fn(usize) -> usize {
    // The end of each character that changes, and by how much what follows it moves in all.
    let mut by = 0;
    let changes: Vec<(usize, isize)> = text
        .match_indices(unseen)
        .map(|(at, c)| {
            by += MARK.len_utf8() as isize - c.len() as isize;
            (at + c.len(), by)
        })
        .collect();
    move |at| {
        let before = changes.partition_point(|(end, _)| *end <= at);
        at.saturating_add_signed(before.checked_sub(1).map_or(0, |i| changes[i].1))
    }
}
