use std::{cell::RefCell, path::PathBuf, rc::Rc};

use crate::{
    Background, Context, ExternalPaths, FileDropEvent, InteractiveElement as _, IntoElement,
    ParentElement as _, PlatformInput, Render, Styled as _, TestAppContext, Window, div, point, px,
    rgb,
};

struct Target {
    dropped: Rc<RefCell<Vec<PathBuf>>>,
}

impl Render for Target {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let dropped = self.dropped.clone();
        div().size_full().child(
            div()
                .size(px(40.))
                .bg(rgb(0x0000ff))
                .drag_over::<ExternalPaths>(|style, _, _, _| style.bg(rgb(0xff0000)))
                .on_drop(move |paths: &ExternalPaths, _, _| {
                    dropped.borrow_mut().extend(paths.paths().iter().cloned());
                }),
        )
    }
}

fn dispatch(cx: &mut crate::VisualTestContext, event: FileDropEvent) {
    cx.update(|window, cx| window.dispatch_event(PlatformInput::FileDrop(event), cx));
}

fn hovered(cx: &mut crate::VisualTestContext) -> bool {
    let hovered = Background::from(rgb(0xff0000));
    cx.update(|window, _| {
        window
            .painted_quads()
            .iter()
            .any(|quad| quad.background == hovered)
    })
}

#[gpui::test]
fn a_file_drag_after_a_key_press_hovers_and_drops(cx: &mut TestAppContext) {
    let dropped = Rc::new(RefCell::new(Vec::new()));
    let (_, cx) = cx.add_window_view({
        let dropped = dropped.clone();
        move |_, _| Target { dropped }
    });
    // The last input was the keyboard's, which suppresses hover until the pointer moves.
    cx.simulate_keystrokes("a");
    let position = point(px(10.), px(10.));
    let paths = || ExternalPaths([PathBuf::from("/a/one.png")].into_iter().collect());

    dispatch(
        cx,
        FileDropEvent::Entered {
            position,
            paths: paths(),
        },
    );
    assert!(hovered(cx), "the target lights up");

    dispatch(cx, FileDropEvent::Submit { position });
    assert_eq!(*dropped.borrow(), [PathBuf::from("/a/one.png")]);
}
