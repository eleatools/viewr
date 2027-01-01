//! Finding what the user typed in a text, whether in capital or small letters.

use std::ops::Range;

/// The most places of a word that are given, more than a line has room for. The rest would only take time.
const MOST: usize = 10_000;

/// A character as it is compared: small, and the sigma at the end of a word like any other.
fn small(c: char) -> impl Iterator<Item = char> {
    c.to_lowercase().map(|c| if c == 'ς' { 'σ' } else { c })
}

/// A text as it is compared.
pub(super) fn lower(text: &str) -> String {
    text.chars().flat_map(small).collect()
}

/// The most bytes of a text that is compared where it is. In a longer one, that could take very long.
const SHORT: usize = 256;

/// Whether a text has this in it, which is as [`lower`] gives it. Every text has nothing in it.
pub(super) fn has(text: &str, wanted: &str) -> bool {
    if text.len() > SHORT || !text.is_ascii() {
        return lower(text).contains(wanted);
    }
    // Without a copy, as there can be very many.
    wanted.is_empty() || text.as_bytes().windows(wanted.len()).any(|part| part.eq_ignore_ascii_case(wanted.as_bytes()))
}

/// Where these words, as [`lower`] gives them, are in a text, as ranges of its bytes.
pub(super) fn places<'a>(text: &str, words: impl IntoIterator<Item = &'a str>) -> Vec<Range<usize>> {
    let mut words = words.into_iter().filter(|word| !word.is_empty()).peekable();
    if words.peek().is_none() {
        return vec![];
    }
    // A small letter can take more or fewer bytes than its capital, so each character is kept with where it starts in both.
    let (mut within, mut starts) = (String::with_capacity(text.len()), vec![]);
    for (at, c) in text.char_indices() {
        starts.push((within.len(), at));
        within.extend(small(c));
    }
    let from = |place: usize| starts[starts.partition_point(|(start, _)| *start <= place) - 1].1;
    let to = |place: usize| starts.get(starts.partition_point(|(start, _)| *start < place)).map_or(text.len(), |(_, at)| *at);
    words
        .flat_map(|word| within.match_indices(word).take(MOST).map(|(at, word)| from(at)..to(at + word.len())).collect::<Vec<_>>())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found<'a>(text: &'a str, typed: &str) -> Vec<&'a str> {
        places(text, lower(typed).split_whitespace()).into_iter().map(|part| &text[part]).collect()
    }

    #[test]
    fn words_are_found_in_capital_and_small_letters() {
        assert_eq!(found("Save as, SAVE all", "save"), ["Save", "SAVE"]);
        assert_eq!(found("Save as", "AS sa"), ["as", "Sa"]);
        assert_eq!(found("ÉLÉE élée", "élÉ"), ["ÉLÉ", "élé"]);
        assert_eq!(found("Save", "x"), [""; 0]);
        for nothing in ["", " \t"] {
            assert_eq!(found("Save", nothing), [""; 0]);
        }
        assert_eq!(found("", "a"), [""; 0]);
    }

    #[test]
    fn places_are_those_of_the_text_where_small_letters_take_other_room() {
        // The small letter of the first takes more bytes, that of the second fewer.
        assert_eq!(found("İİ one", "one"), ["one"]);
        assert_eq!(found("ẞẞ one", "one"), ["one"]);
        assert_eq!(found("KK one", "k"), ["K", "K"]);
        assert_eq!(found("İstanbul", "i"), ["İ"], "a part of a character is all of it");
        assert_eq!(found("aİ", "\u{307}"), ["İ"]);
        assert_eq!(found("ΟΔΟΣ οδος οδοσα", "οδος"), ["ΟΔΟΣ", "οδος", "οδοσ"]);
        assert_eq!(found("👍 Save 👍", "👍"), ["👍", "👍"]);
    }

    #[test]
    fn a_very_long_text_does_not_give_more_places_than_a_line_shows() {
        let text = "ab".repeat(MOST + 1);
        assert_eq!(places(&text, ["a", "b"]).len(), 2 * MOST);
    }

    #[test]
    fn long_and_short_texts_are_searched_alike() {
        for text in ["", "a", "Save AS", &"xY".repeat(SHORT)] {
            for typed in ["", "a", "save as", "e a", "yx", "x\u{301}", &"xy".repeat(SHORT), &"xy".repeat(SHORT + 1)] {
                assert_eq!(has(text, typed), lower(text).contains(typed), "{text} {typed}");
            }
        }
    }

    #[test]
    fn random_text_is_marked_where_it_is_found() {
        // The same numbers in every run, so that a failure can be found again.
        let mut seed = 2_463_534_242_u32;
        let mut random = |below: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as usize % below
        };
        let chars: Vec<char> = "aAiIİıſKkßẞΣσςéÉ\u{301}\u{307}👍 م\0\u{202E}".chars().collect();
        for _ in 0..20_000 {
            let mut text = |most| (0..random(most)).map(|_| chars[random(chars.len())]).collect::<String>();
            let (text, typed) = (text(12), lower(&text(4)));
            let parts = places(&text, [typed.as_str()]);
            assert_eq!(!parts.is_empty(), !typed.is_empty() && lower(&text).contains(&typed), "{text:?} {typed:?}");
            assert_eq!(has(&text, &typed), lower(&text).contains(&typed), "{text:?} {typed:?}");
            for part in parts {
                assert!(lower(&text[part.clone()]).contains(&typed), "{text:?} {typed:?} {part:?}");
            }
        }
    }
}
