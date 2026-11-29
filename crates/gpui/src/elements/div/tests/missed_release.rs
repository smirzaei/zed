use super::*;
use crate::{EmptyView, Modifiers, PlatformInput, VisualTestContext};

#[derive(Default)]
struct MissedReleaseTestView {
    hidden: bool,
    parent_hides: bool,
    clicks: Rc<Cell<usize>>,
    width: Rc<Cell<Pixels>>,
    stop_bubble: Rc<Cell<bool>>,
}

impl Render for MissedReleaseTestView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.clicks.clone();
        let width = self.width.clone();
        let stop_bubble = self.stop_bubble.clone();
        let target = div()
            .id("target")
            .size(px(10.))
            .active(|style| style.size(px(20.)))
            .when(self.hidden && !self.parent_hides, |target| {
                target.invisible()
            })
            .on_click(move |_, _, _| clicks.set(clicks.get() + 1))
            .on_drag((), |_, _, _, cx| cx.new(|_| EmptyView))
            .child(
                canvas(
                    move |bounds, _, _| width.set(bounds.size.width),
                    |_, _, _, _| {},
                )
                .size_full(),
            )
            .child(div().absolute().top_0().left_0().size_full().on_mouse_up(
                MouseButton::Left,
                move |_, _, cx| {
                    if stop_bubble.get() {
                        cx.stop_propagation();
                    }
                },
            ));
        div()
            .size_full()
            .capture_any_mouse_up(|event, _, cx| {
                if event.position == STOPPED {
                    cx.stop_propagation();
                }
            })
            .child(
                div()
                    .when(self.hidden && self.parent_hides, |parent| {
                        parent.invisible()
                    })
                    .child(target),
            )
    }
}

const TARGET: Point<Pixels> = point(px(5.), px(5.));
const ELSEWHERE: Point<Pixels> = point(px(50.), px(50.));
/// A place on the target where an ancestor stops releases in their capture phase.
const STOPPED: Point<Pixels> = point(px(2.), px(2.));

fn down(position: Point<Pixels>, button: MouseButton) -> PlatformInput {
    MouseDownEvent {
        position,
        button,
        modifiers: Modifiers::none(),
        click_count: 1,
        first_mouse: false,
    }
    .to_platform_input()
}

fn up(position: Point<Pixels>, button: MouseButton) -> PlatformInput {
    MouseUpEvent {
        position,
        button,
        modifiers: Modifiers::none(),
        click_count: 1,
    }
    .to_platform_input()
}

fn moved(position: Point<Pixels>) -> PlatformInput {
    MouseMoveEvent {
        position,
        pressed_button: None,
        modifiers: Modifiers::none(),
    }
    .to_platform_input()
}

/// Dispatches `events` with no frame drawn between them.
fn dispatch(cx: &mut VisualTestContext, events: impl IntoIterator<Item = PlatformInput>) {
    cx.update(|window, cx| {
        for event in events {
            window.dispatch_event(event, cx);
        }
    });
}

fn press_hide_and_release(cx: &mut VisualTestContext, view: &Entity<MissedReleaseTestView>) {
    dispatch(cx, [down(TARGET, MouseButton::Left)]);
    view.update(cx, |view, cx| {
        view.hidden = true;
        cx.notify();
    });
    dispatch(cx, [up(ELSEWHERE, MouseButton::Left)]);
    view.update(cx, |view, cx| {
        view.hidden = false;
        cx.notify();
    });
}

#[crate::test]
fn a_press_released_while_hidden_fires_no_later_click(cx: &mut TestAppContext) {
    for parent_hides in [false, true] {
        let clicks = Rc::new(Cell::new(0));
        let width = Rc::new(Cell::new(px(0.)));
        let (view, cx) = cx.add_window_view({
            let clicks = clicks.clone();
            let width = width.clone();
            move |_, _| MissedReleaseTestView {
                parent_hides,
                clicks,
                width,
                ..Default::default()
            }
        });
        dispatch(cx, [down(TARGET, MouseButton::Left)]);
        assert_eq!(
            width.get(),
            px(20.),
            "pressed, parent hides: {parent_hides}"
        );
        dispatch(cx, [up(TARGET, MouseButton::Left)]);
        clicks.set(0);

        press_hide_and_release(cx, &view);
        assert_eq!(
            width.get(),
            px(10.),
            "not pressed, parent hides: {parent_hides}"
        );
        dispatch(
            cx,
            [
                down(TARGET, MouseButton::Right),
                up(TARGET, MouseButton::Right),
            ],
        );
        assert_eq!(clicks.get(), 0, "right-click, parent hides: {parent_hides}");

        press_hide_and_release(cx, &view);
        dispatch(
            cx,
            [
                down(ELSEWHERE, MouseButton::Left),
                up(TARGET, MouseButton::Left),
            ],
        );
        assert_eq!(
            clicks.get(),
            0,
            "dragged onto, parent hides: {parent_hides}"
        );
        assert_eq!(
            width.get(),
            px(10.),
            "not pressed, parent hides: {parent_hides}"
        );

        cx.simulate_click(TARGET, Modifiers::none());
        assert_eq!(clicks.get(), 1, "a click, parent hides: {parent_hides}");
    }
}

#[crate::test]
fn a_release_stopped_before_the_element_ends_its_press(cx: &mut TestAppContext) {
    let clicks = Rc::new(Cell::new(0));
    let width = Rc::new(Cell::new(px(0.)));
    let (_, cx) = cx.add_window_view({
        let clicks = clicks.clone();
        let width = width.clone();
        move |_, _| MissedReleaseTestView {
            clicks,
            width,
            ..Default::default()
        }
    });

    // Each gesture follows the stopped release before a frame could end the press.
    dispatch(
        cx,
        [
            down(TARGET, MouseButton::Left),
            up(STOPPED, MouseButton::Left),
            moved(ELSEWHERE),
        ],
    );
    assert!(!cx.update(|_, cx| cx.has_active_drag()), "a drag");

    dispatch(
        cx,
        [
            down(TARGET, MouseButton::Left),
            up(STOPPED, MouseButton::Left),
            down(TARGET, MouseButton::Right),
            up(TARGET, MouseButton::Right),
        ],
    );
    assert_eq!(clicks.get(), 0, "right-click");

    dispatch(cx, [down(TARGET, MouseButton::Left)]);
    assert_eq!(width.get(), px(20.), "pressed");
    dispatch(cx, [up(STOPPED, MouseButton::Left)]);
    assert_eq!(width.get(), px(10.), "not pressed");

    cx.simulate_click(TARGET, Modifiers::none());
    assert_eq!(clicks.get(), 1, "a click");
}

#[crate::test]
fn a_click_that_a_release_stopped_short_of_fires_on_no_later_release(cx: &mut TestAppContext) {
    let clicks = Rc::new(Cell::new(0));
    let stop_bubble = Rc::new(Cell::new(true));
    let (_, cx) = cx.add_window_view({
        let clicks = clicks.clone();
        let stop_bubble = stop_bubble.clone();
        move |_, _| MissedReleaseTestView {
            clicks,
            stop_bubble,
            ..Default::default()
        }
    });

    dispatch(
        cx,
        [
            down(TARGET, MouseButton::Left),
            up(TARGET, MouseButton::Left),
            down(TARGET, MouseButton::Right),
            up(TARGET, MouseButton::Right),
        ],
    );
    assert_eq!(clicks.get(), 0);

    stop_bubble.set(false);
    cx.simulate_click(TARGET, Modifiers::none());
    assert_eq!(clicks.get(), 1, "a click");
}
