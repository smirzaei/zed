use core::str;

use gpui::{ExternalPaths, Pixels, Point, px};
use gpui_util::ResultExt as _;

use crate::linux::uri_list;

/// The most bytes of a drag's file list that a drop reads. A list that is longer is refused, since
/// it can't be read whole.
const MAX_FILE_LIST_BYTES: u32 = 1 << 20;

/// What `MAX_FILE_LIST_BYTES` is as `get_property` counts a length, in 32-bit words.
pub(super) const MAX_FILE_LIST_WORDS: u32 = MAX_FILE_LIST_BYTES / 4;

const _: () = assert!(
    MAX_FILE_LIST_BYTES.is_multiple_of(4),
    "a length in words holds the bound whole"
);

/// The files that the property of a drag's file list names, read as `value` with `bytes_after`
/// bytes left unread. `incremental` says that the property holds the size of a transfer in
/// increments, not the list. `None` if the list can't be read whole, isn't text, or names no
/// file.
pub(super) fn file_list(
    value: &[u8],
    bytes_after: u32,
    incremental: bool,
) -> Option<ExternalPaths> {
    if incremental || bytes_after != 0 {
        log::warn!(
            "Ignoring a drag whose file list is over {MAX_FILE_LIST_BYTES} bytes or comes in increments"
        );
        return None;
    }
    let list = str::from_utf8(value).log_err()?;
    uri_list::files(list)
}

/// The data type to ask a drag's source for, out of the types it `offered`: `uri_list`, if it is
/// among them, since a source can list a plain-text type first, as GTK lists one of bare paths,
/// and otherwise the first that `supported` takes.
pub(super) fn preferred_type(
    offered: impl IntoIterator<Item = u32>,
    uri_list: u32,
    supported: impl Fn(u32) -> bool,
) -> Option<u32> {
    let mut first = None;
    for atom in offered {
        if atom == uri_list {
            return Some(atom);
        }
        if first.is_none() && supported(atom) {
            first = Some(atom);
        }
    }
    first
}

/// The pointer position in logical pixels, from `win_x` and `win_y`, which the X server gives in
/// the window's device pixels, at `scale_factor` device pixels to a logical one.
pub(super) fn position(win_x: i16, win_y: i16, scale_factor: f32) -> Point<Pixels> {
    Point::new(
        px(f32::from(win_x) / scale_factor),
        px(f32::from(win_y) / scale_factor),
    )
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use gpui::{point, px};

    use super::{file_list, position, preferred_type};

    #[test]
    fn a_list_read_whole_names_its_files() {
        let list = b"file:///home/me/one.png\r\nfile:///home/me/two.png\r\n";

        let files = file_list(list, 0, false).unwrap();

        assert_eq!(
            files.paths(),
            [
                PathBuf::from("/home/me/one.png"),
                PathBuf::from("/home/me/two.png")
            ]
        );
    }

    #[test]
    fn a_list_that_names_no_file_is_refused() {
        assert!(file_list(b"just some text", 0, false).is_none());
        assert!(file_list(b"https://example.com/a.png\r\n", 0, false).is_none());
        assert!(file_list(b"", 0, false).is_none());
    }

    #[test]
    fn a_list_with_bytes_left_unread_is_refused() {
        assert!(file_list(b"file:///home/me/one.png\r\nfile:///hom", 1, false).is_none());
    }

    #[test]
    fn the_start_of_a_transfer_in_increments_is_refused() {
        // What the property holds then is the size of the transfer, as 32-bit words.
        let start = 299_000u32.to_ne_bytes();

        assert!(file_list(&start, 0, true).is_none());
    }

    #[test]
    fn a_list_that_is_no_text_is_refused() {
        assert!(file_list(&[0xff, 0xfe], 0, false).is_none());
    }

    #[test]
    fn a_position_is_in_logical_pixels_at_any_scale() {
        assert_eq!(position(300, 120, 1.), point(px(300.), px(120.)));
        assert_eq!(position(300, 120, 2.), point(px(150.), px(60.)));
        assert_eq!(position(-6, 3, 1.5), point(px(-4.), px(2.)));
    }

    #[test]
    fn a_source_that_offers_the_uri_list_is_asked_for_it_before_a_text_type() {
        const URI_LIST: u32 = 7;
        let supported = |atom: u32| matches!(atom, 3 | 4 | URI_LIST);

        assert_eq!(
            preferred_type([3, 4, URI_LIST], URI_LIST, supported),
            Some(URI_LIST)
        );
        assert_eq!(
            preferred_type([9, URI_LIST, 3], URI_LIST, supported),
            Some(URI_LIST)
        );
    }

    #[test]
    fn without_the_uri_list_the_first_supported_type_is_asked_for() {
        const URI_LIST: u32 = 7;
        let supported = |atom: u32| matches!(atom, 3 | 4 | URI_LIST);

        assert_eq!(preferred_type([9, 4, 3], URI_LIST, supported), Some(4));
        assert_eq!(preferred_type([9, 8], URI_LIST, supported), None);
        assert_eq!(preferred_type([], URI_LIST, supported), None);
    }
}
