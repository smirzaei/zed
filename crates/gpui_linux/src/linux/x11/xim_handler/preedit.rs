use std::ops::Range;

/// A composition from the XIM server's preedit draw.
pub struct XimPreedit {
    pub text: String,
    /// The input method's caret in `text`, as an empty range of UTF-16 offsets. `None` when the
    /// caret falls outside `text`.
    pub selected: Option<Range<usize>>,
}

impl XimPreedit {
    /// Takes `caret` as the preedit draw gives it, in characters of `text`.
    pub fn new(text: String, caret: i32) -> Self {
        let selected = Self::utf16_offset(&text, caret).map(|offset| offset..offset);
        Self { text, selected }
    }

    fn utf16_offset(text: &str, caret: i32) -> Option<usize> {
        let caret = usize::try_from(caret).ok()?;
        let mut chars = text.chars();
        let mut offset = 0;
        for _ in 0..caret {
            offset += chars.next()?.len_utf16();
        }
        Some(offset)
    }
}

#[cfg(test)]
mod tests {
    use std::ops::Range;

    use super::XimPreedit;

    fn selected(text: &str, caret: i32) -> Option<Range<usize>> {
        XimPreedit::new(text.to_string(), caret).selected
    }

    #[test]
    fn ascii_carets_map_one_to_one() {
        assert_eq!(selected("abc", 0), Some(0..0));
        assert_eq!(selected("abc", 2), Some(2..2));
        assert_eq!(selected("abc", 3), Some(3..3));
        assert_eq!(selected("", 0), Some(0..0));
    }

    #[test]
    fn multibyte_characters_count_as_one_utf16_unit() {
        assert_eq!(selected("かきくけこ", 2), Some(2..2));
        assert_eq!(selected("かきくけこ", 5), Some(5..5));
    }

    #[test]
    fn characters_outside_the_bmp_count_as_two_utf16_units() {
        assert_eq!(selected("a😀b", 2), Some(3..3));
        assert_eq!(selected("a😀b", 3), Some(4..4));
    }

    #[test]
    fn carets_outside_the_text_give_no_range() {
        assert_eq!(selected("abc", -1), None);
        assert_eq!(selected("abc", 4), None);
        assert_eq!(selected("", 1), None);
        assert_eq!(selected("かき", i32::MAX), None);
    }
}
