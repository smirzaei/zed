use gpui::KeyDownEvent;
use xkbcommon::xkb::Keycode;

use super::WaylandClientState;
use crate::linux::keystroke_from_xkb;

impl WaylandClientState {
    /// Builds a repeat of a held key from the keymap state and modifiers as
    /// they are when the repeat fires, so a modifier changed during the repeat
    /// changes it. Returns `None` until a keymap loads.
    pub(super) fn repeat_key_down(&self, keycode: Keycode) -> Option<KeyDownEvent> {
        let keymap_state = self.keymap_state.as_ref()?;
        Some(KeyDownEvent {
            keystroke: keystroke_from_xkb(keymap_state, self.modifiers, keycode),
            is_held: true,
            prefer_character_input: false,
        })
    }
}
