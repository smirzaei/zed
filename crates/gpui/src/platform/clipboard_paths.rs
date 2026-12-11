use std::path::PathBuf;

use crate::{ClipboardEntry, ClipboardItem, ClipboardString, ExternalPaths};

fn files(paths: &[&str]) -> ClipboardEntry {
    ClipboardEntry::ExternalPaths(ExternalPaths(paths.iter().map(PathBuf::from).collect()))
}

fn string(text: &str) -> ClipboardEntry {
    ClipboardEntry::String(ClipboardString::new(text.to_owned()))
}

#[test]
fn an_item_of_files_alone_gives_their_paths_one_to_a_line() {
    let item = ClipboardItem {
        entries: vec![
            files(&["/a/one.png", "/b/two.png"]),
            files(&["/c/three.png"]),
        ],
    };

    assert_eq!(
        item.text().as_deref(),
        Some("/a/one.png\n/b/two.png\n/c/three.png")
    );
}

#[test]
fn a_single_file_gives_its_path_alone() {
    let item = ClipboardItem {
        entries: vec![files(&["/a/one.png"])],
    };

    assert_eq!(item.text().as_deref(), Some("/a/one.png"));
}

#[test]
fn the_text_of_an_item_wins_over_its_files() {
    let item = ClipboardItem {
        entries: vec![files(&["/a/one.png"]), string("one.png")],
    };

    assert_eq!(item.text().as_deref(), Some("one.png"));
}
