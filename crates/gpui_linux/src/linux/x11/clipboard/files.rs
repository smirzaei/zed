use gpui::{ClipboardItem, ExternalPaths};
use gpui_util::ResultExt as _;

use super::{Clipboard, ClipboardKind, Inner, Result, XContext};
use crate::linux::uri_list;

impl Clipboard {
    /// The clipboard's text or image, as `get_any` reads it, preceded by the files its
    /// `text/uri-list` names, if it names any. File managers offer that list beside a text of the
    /// paths or none at all.
    pub(crate) fn get_item(&self, selection: ClipboardKind) -> Result<ClipboardItem> {
        let files = self.get_files(selection);
        let rest = self.get_any(selection);
        let Some(files) = files else {
            return rest;
        };
        Ok(uri_list::with_files(files, rest.ok()))
    }

    /// Reads the list only if the owner offers it, since an owner can answer a request for a
    /// format it doesn't offer slowly.
    fn get_files(&self, selection: ClipboardKind) -> Option<ExternalPaths> {
        let atoms = &self.inner.atoms;
        let reader = XContext::new(&self.inner.display).log_err()?;
        let targets = self
            .inner
            .read_single(&reader, selection, atoms.TARGETS)
            .ok()?;
        if targets.format != atoms.ATOM
            || !Inner::parse_formats(&targets.bytes).contains(&atoms.URI_LIST)
        {
            return None;
        }
        let list = self
            .inner
            .read_single(&reader, selection, atoms.URI_LIST)
            .log_err()?;
        let list = String::from_utf8(list.bytes).log_err()?;
        uri_list::files(&list)
    }
}
