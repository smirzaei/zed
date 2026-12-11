use x11rb::protocol::xproto::Atom;

/// The formats that a clipboard read asks for, in order of precedence: the text formats first, as
/// Wayland and macOS read, so that a source that offers a text and an image gives its text.
pub(super) fn read_order(texts: &[Atom], images: impl Iterator<Item = Atom>) -> Vec<Atom> {
    texts.iter().copied().chain(images).collect()
}

#[cfg(test)]
mod tests {
    use super::read_order;

    #[test]
    fn text_formats_come_before_image_formats() {
        let texts = [10, 11, 12];
        let images = [1, 2];

        let order = read_order(&texts, images.into_iter());

        assert_eq!(order, [10, 11, 12, 1, 2]);
    }
}
