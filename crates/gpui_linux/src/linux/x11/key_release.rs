use x11rb::protocol::Event;

/// Holds a key release until the next event shows whether it is an auto-repeat's. A release
/// that a newer one displaces is followed by another release, not a press, so it can't be
/// an auto-repeat's and goes to `events` first.
pub(super) fn hold(held: &mut Option<Event>, release: Event, events: &mut Vec<Event>) {
    if let Some(displaced) = held.replace(release) {
        events.push(displaced);
    }
}

#[cfg(test)]
mod tests {
    use x11rb::protocol::{Event, xproto::KeyReleaseEvent};

    use super::hold;

    fn release(detail: u8) -> Event {
        Event::KeyRelease(KeyReleaseEvent {
            detail,
            ..Default::default()
        })
    }

    fn keycode(event: &Event) -> u8 {
        let Event::KeyRelease(release) = event else {
            unreachable!("only key releases are held")
        };
        release.detail
    }

    #[test]
    fn a_displaced_release_is_passed_on_before_the_newer_one_is_held() {
        let mut held = None;
        let mut events = Vec::new();

        hold(&mut held, release(9), &mut events);
        assert!(events.is_empty());

        hold(&mut held, release(44), &mut events);
        let passed: Vec<u8> = events.iter().map(keycode).collect();
        assert_eq!(passed, [9]);
        assert_eq!(held.as_ref().map(keycode), Some(44));
    }
}
