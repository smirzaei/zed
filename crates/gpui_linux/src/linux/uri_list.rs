use gpui::{ClipboardEntry, ClipboardItem, ExternalPaths};
use gpui_util::ResultExt as _;
use smallvec::SmallVec;
use url::Url;

/// The files that a `text/uri-list` names, in its order, or `None` if it names none.
/// Lines of other URIs, comments, and blank lines name no file.
pub(crate) fn files(list: &str) -> Option<ExternalPaths> {
    let paths: SmallVec<[_; 2]> = list
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| Url::parse(line).log_err())
        .filter(|url| url.scheme() == "file")
        .filter_map(|url| match url.to_file_path() {
            Ok(path) => Some(path),
            Err(()) => {
                log::error!("Failed to turn {url:?} into a file path");
                None
            }
        })
        .collect();
    (!paths.is_empty()).then_some(ExternalPaths(paths))
}

/// An item of `files` first, as the macOS pasteboard gives copied files, followed by the entries
/// of `rest`, the text or image that the clipboard offers beside them.
pub(crate) fn with_files(files: ExternalPaths, rest: Option<ClipboardItem>) -> ClipboardItem {
    let rest = rest.into_iter().flat_map(ClipboardItem::into_entries);
    let entries = std::iter::once(ClipboardEntry::ExternalPaths(files))
        .chain(rest)
        .collect();
    ClipboardItem { entries }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use gpui::{ClipboardEntry, ClipboardItem};

    use super::{files, with_files};

    fn paths(list: &str) -> Option<Vec<PathBuf>> {
        files(list).map(|files| files.paths().to_vec())
    }

    #[test]
    fn a_list_names_its_files_in_order_with_their_escapes_undone() {
        let list = "file:///home/me/one.png\r\nfile:///home/me/a%20b.jpg\r\n";

        assert_eq!(
            paths(list),
            Some(vec![
                PathBuf::from("/home/me/one.png"),
                PathBuf::from("/home/me/a b.jpg")
            ])
        );
    }

    #[test]
    fn comments_blank_lines_and_other_uris_name_no_file() {
        let list = "# copied\n\nhttps://example.com/a.png\nfile:///home/me/one.png\n";

        assert_eq!(paths(list), Some(vec![PathBuf::from("/home/me/one.png")]));
        assert_eq!(paths("# copied\n\nhttps://example.com/a.png\n"), None);
        assert_eq!(paths(""), None);
    }

    #[test]
    fn a_line_that_is_no_uri_names_no_file() {
        assert_eq!(paths("/home/me/one.png\n"), None, "a path alone");
        assert_eq!(paths("not a uri"), None);
    }

    #[test]
    fn files_come_before_the_text_or_image_they_come_with() {
        let list = files("file:///home/me/one.png").unwrap();

        let alone = with_files(list.clone(), None);
        let with_text = with_files(list, Some(ClipboardItem::new_string("one.png".to_owned())));

        assert!(matches!(
            alone.entries(),
            [ClipboardEntry::ExternalPaths(_)]
        ));
        assert!(matches!(
            with_text.entries(),
            [ClipboardEntry::ExternalPaths(_), ClipboardEntry::String(_)]
        ));
        assert_eq!(with_text.text().as_deref(), Some("one.png"));
    }
}
