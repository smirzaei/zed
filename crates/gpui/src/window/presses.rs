use std::{cell::RefCell, rc::Rc};

use crate::{ElementClickedState, MouseDownEvent};

/// The presses that elements recorded since the last mouse button release.
/// Each ends at the first release after it, even one its element missed
/// because it or an ancestor was hidden, or because another listener
/// stopped the release before it reached the element.
#[derive(Default)]
pub(crate) struct Presses {
    mouse_downs: Vec<Rc<RefCell<Option<MouseDownEvent>>>>,
    clicked_states: Vec<Rc<RefCell<ElementClickedState>>>,
}

impl Presses {
    pub(crate) fn push_mouse_down(&mut self, mouse_down: Rc<RefCell<Option<MouseDownEvent>>>) {
        self.mouse_downs.push(mouse_down);
    }

    pub(crate) fn push_clicked_state(&mut self, state: Rc<RefCell<ElementClickedState>>) {
        self.clicked_states.push(state);
    }

    /// Ends every press, and returns whether one was still live, which means
    /// its element missed the release.
    pub(super) fn end(&mut self) -> bool {
        let mut missed = false;
        for mouse_down in self.mouse_downs.drain(..) {
            // A release dispatched from inside the listener that holds the
            // press, such as a drag's, leaves that press to the listener.
            let Ok(mut mouse_down) = mouse_down.try_borrow_mut() else {
                continue;
            };
            missed |= mouse_down.take().is_some();
        }
        for state in self.clicked_states.drain(..) {
            missed |= state.take() != ElementClickedState::default();
        }
        missed
    }
}
