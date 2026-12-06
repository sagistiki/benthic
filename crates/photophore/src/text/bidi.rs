//! The order of a line: which typed letter stands at each place on the screen.
//!
//! The order is the Unicode bidirectional algorithm's (UAX #9), from `unicode-bidi`.
//! Brackets are turned here, since `unicode-bidi` only puts letters in order.

use unicode_bidi::{BidiInfo, Level};

/// A line as typed and as drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct VisualLine {
    /// For each place on the screen, left to right: which typed letter stands there.
    pub order: Vec<usize>,
    /// For each place on the screen: whether the letter there is in a stretch read from the right.
    pub right: Vec<bool>,
    /// Whether the line is set from the right.
    pub from_right: bool,
}

/// The order of `line`. `base` None: the line's own direction, from its first
/// strong letter (UAX #9 P2, P3); a line with none is left to right.
pub fn visual_map(line: &str, base: Option<bool>) -> VisualLine {
    let level = base.map(|right| if right { Level::rtl() } else { Level::ltr() });
    let info = BidiInfo::new(line, level);
    // the char index of each byte that starts a letter
    let mut index_of = vec![0usize; line.len() + 1];
    for (i, (byte, _)) in line.char_indices().enumerate() {
        index_of[byte] = i;
    }
    let mut order = Vec::with_capacity(line.chars().count());
    let mut right = Vec::with_capacity(order.capacity());
    for para in &info.paragraphs {
        let (levels, runs) = info.visual_runs(para, para.range.clone());
        for run in runs {
            let odd = levels[run.start].is_rtl();
            let letters: Vec<usize> = line[run.clone()]
                .char_indices()
                .map(|(b, _)| index_of[run.start + b])
                .collect();
            if odd {
                order.extend(letters.iter().rev());
            } else {
                order.extend(letters.iter());
            }
            right.extend(std::iter::repeat_n(odd, letters.len()));
        }
    }
    let from_right = info
        .paragraphs
        .first()
        .map_or(base.unwrap_or(false), |p| p.level.is_rtl());
    VisualLine {
        order,
        right,
        from_right,
    }
}

/// A point, an accent, a joiner, a variation selector, a skin tone: one with the letter before it.
pub fn joins_before(c: char) -> bool {
    matches!(c,
        '\u{0300}'..='\u{036F}'
        | '\u{0591}'..='\u{05BD}'
        | '\u{05BF}'
        | '\u{05C1}'
        | '\u{05C2}'
        | '\u{05C4}'
        | '\u{05C5}'
        | '\u{05C7}'
        | '\u{0610}'..='\u{061A}'
        | '\u{064B}'..='\u{065F}'
        | '\u{0670}'
        | '\u{1AB0}'..='\u{1AFF}'
        | '\u{1DC0}'..='\u{1DFF}'
        | '\u{20D0}'..='\u{20FF}'
        | '\u{FB1E}'
        | '\u{FE20}'..='\u{FE2F}'
        | '\u{200D}'
        | '\u{FE00}'..='\u{FE0F}'
        | '\u{1F3FB}'..='\u{1F3FF}')
}

/// The letter as it is drawn in a stretch read from the right: brackets and their kind turned.
pub fn mirrored(c: char) -> char {
    match c {
        '(' => ')',
        ')' => '(',
        '[' => ']',
        ']' => '[',
        '{' => '}',
        '}' => '{',
        '<' => '>',
        '>' => '<',
        '«' => '»',
        '»' => '«',
        '‹' => '›',
        '›' => '‹',
        c => c,
    }
}

/// Whether a letter only steers direction (LRM, RLM, ALM, the embeddings,
/// overrides and isolates, a byte order mark) and is not drawn.
pub fn steers(c: char) -> bool {
    matches!(c,
        '\u{200E}' | '\u{200F}' | '\u{061C}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(line: &str, base: Option<bool>) -> Vec<usize> {
        visual_map(line, base).order
    }

    #[test]
    fn latin_and_hebrew_alone() {
        assert_eq!(order("abc", None), [0, 1, 2]);
        assert_eq!(order("שלום", None), [3, 2, 1, 0]);
        assert!(visual_map("שלום", None).from_right && !visual_map("abc", None).from_right);
    }

    #[test]
    fn a_hebrew_word_in_a_latin_line() {
        assert_eq!(order("abc שלום", None), [0, 1, 2, 3, 7, 6, 5, 4]);
    }

    #[test]
    fn a_latin_word_in_a_hebrew_line() {
        assert_eq!(order("שלום abc", None), [5, 6, 7, 4, 3, 2, 1, 0]);
    }

    #[test]
    fn a_number_in_a_hebrew_line_keeps_its_own_order() {
        assert_eq!(order("שלום 123", None), [5, 6, 7, 4, 3, 2, 1, 0]);
    }

    #[test]
    fn the_base_can_be_given() {
        assert!(visual_map("123", Some(true)).from_right);
        // a Latin word stays left to right in a right-to-left line
        assert_eq!(order("abc", Some(true)), [0, 1, 2]);
    }

    #[test]
    fn points_stay_with_their_letter() {
        let word = "שָׁלוֹם";
        let o = order(word, None);
        assert_eq!(o.len(), 7);
        let letters: Vec<char> = word.chars().collect();
        for (v, typed) in o.iter().enumerate() {
            if joins_before(letters[*typed]) {
                assert!(v > 0, "a point first");
                // its letter stands next to it on the screen
                let near = [v.checked_sub(1), Some(v + 1)]
                    .into_iter()
                    .flatten()
                    .filter_map(|p| o.get(p))
                    .any(|t| *t + 1 == *typed || (joins_before(letters[*t]) && *t + 1 == *typed));
                assert!(
                    near,
                    "the point typed at {typed} stands away from its letter: {o:?}"
                );
            }
        }
    }

    #[test]
    fn brackets_turn_in_a_right_to_left_stretch() {
        assert_eq!(mirrored('('), ')');
        assert_eq!(mirrored('['), ']');
        assert_eq!(mirrored('«'), '»');
        assert_eq!(mirrored('a'), 'a');
        let m = visual_map("(שלום)", None);
        assert_eq!(m.order, [5, 4, 3, 2, 1, 0]);
        // the closing bracket, drawn first, is drawn turned
        assert!(m.right[0]);
    }

    #[test]
    fn odd_lines() {
        assert_eq!(order("", None), Vec::<usize>::new());
        for line in [
            "123 456",
            "...",
            "\u{FEFF}Hello (world)",
            "\u{200F}abc",
            "a\u{2067}שלום\u{2069}b",
            "\u{202E}abc\u{202C}",
        ] {
            let mut o = order(line, None);
            o.sort();
            assert_eq!(o, (0..line.chars().count()).collect::<Vec<_>>(), "{line:?}");
        }
        assert!(!visual_map("\u{FEFF}Hello (world)", None).from_right);
        assert!(steers('\u{200F}') && steers('\u{FEFF}') && steers('\u{2067}') && !steers('a'));
        let signs: String = "1+".repeat(30_000);
        let started = std::time::Instant::now();
        assert_eq!(visual_map(&signs, Some(true)).order.len(), 60_000);
        assert!(started.elapsed().as_secs_f32() < 1.0);
    }
}
