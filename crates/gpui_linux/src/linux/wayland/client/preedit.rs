use std::ops::Range;

/// A composition from the input method's `preedit_string` event.
pub(super) struct ImePreedit {
    pub(super) text: String,
    /// The input method's cursor in `text`, in UTF-16 offsets: an empty range
    /// for a caret, or the segment it converts. `None` when the cursor is
    /// hidden or its offsets don't fit `text`.
    pub(super) selected: Option<Range<usize>>,
}

impl ImePreedit {
    /// Takes `cursor_begin` and `cursor_end` as the event gives them, in bytes
    /// of `text`.
    pub(super) fn new(text: String, cursor_begin: i32, cursor_end: i32) -> Self {
        let selected = Self::utf16_range(&text, cursor_begin, cursor_end);
        Self { text, selected }
    }

    fn utf16_range(text: &str, begin: i32, end: i32) -> Option<Range<usize>> {
        let begin = usize::try_from(begin).ok()?;
        let end = usize::try_from(end).ok()?;
        let selected = text.get(begin..end)?;
        let start = text[..begin].encode_utf16().count();
        Some(start..start + selected.encode_utf16().count())
    }
}

#[cfg(test)]
mod tests {
    use std::ops::Range;

    use super::ImePreedit;

    fn selected(text: &str, begin: i32, end: i32) -> Option<Range<usize>> {
        ImePreedit::new(text.to_string(), begin, end).selected
    }

    #[test]
    fn ascii_offsets_map_one_to_one() {
        assert_eq!(selected("abc", 1, 2), Some(1..2));
        assert_eq!(selected("abc", 0, 3), Some(0..3));
    }

    #[test]
    fn equal_offsets_give_a_caret() {
        assert_eq!(selected("abc", 0, 0), Some(0..0));
        assert_eq!(selected("abc", 3, 3), Some(3..3));
        assert_eq!(selected("", 0, 0), Some(0..0));
    }

    #[test]
    fn multibyte_characters_count_as_one_utf16_unit() {
        assert_eq!(selected("かきくけこ", 0, 6), Some(0..2));
        assert_eq!(selected("かきくけこ", 6, 15), Some(2..5));
        assert_eq!(selected("aあb", 4, 5), Some(2..3));
    }

    #[test]
    fn characters_outside_the_bmp_count_as_two_utf16_units() {
        assert_eq!(selected("a😀b", 1, 5), Some(1..3));
        assert_eq!(selected("a😀b", 5, 6), Some(3..4));
    }

    #[test]
    fn a_hidden_cursor_gives_no_range() {
        assert_eq!(selected("abc", -1, -1), None);
    }

    #[test]
    fn offsets_that_dont_fit_the_text_give_no_range() {
        assert_eq!(selected("abc", -1, 2), None);
        assert_eq!(selected("abc", 2, 1), None);
        assert_eq!(selected("abc", 0, 4), None);
        assert_eq!(selected("abc", 4, 4), None);
        assert_eq!(selected("日本", 1, 3), None);
        assert_eq!(selected("日本", 0, 2), None);
    }
}
