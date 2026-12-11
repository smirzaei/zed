use gpui::{ClipboardItem, ExternalPaths};
use gpui_util::ResultExt as _;
use wayland_client::Connection;

use super::{DataOffer, FILE_LIST_MIME_TYPE, ReceiveData};
use crate::linux::uri_list;

impl<T: ReceiveData> DataOffer<T> {
    /// The offer's text or image, preceded by the files its `text/uri-list` names, if it names any.
    /// File managers offer that list beside a text of the paths or none at all.
    pub(super) fn read_item(&self, connection: &Connection) -> Option<ClipboardItem> {
        let files = self.read_files(connection);
        let rest = self
            .read_text(connection)
            .or_else(|| self.read_image(connection));
        let Some(files) = files else {
            return rest;
        };
        Some(uri_list::with_files(files, rest))
    }

    fn read_files(&self, connection: &Connection) -> Option<ExternalPaths> {
        if !self.has_mime_type(FILE_LIST_MIME_TYPE) {
            return None;
        }
        let bytes = self.read_bytes(connection, FILE_LIST_MIME_TYPE)?;
        let list = String::from_utf8(bytes).log_err()?;
        uri_list::files(&list)
    }
}
