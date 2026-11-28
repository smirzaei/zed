use super::*;

use std::io::Write as _;

use wayland_client::EventQueue;

struct TestClient {
    conn: Connection,
    qh: QueueHandle<WaylandClientStatePtr>,
    keyboard: wl_keyboard::WlKeyboard,
    client: WaylandClientStatePtr,
    state: Rc<RefCell<WaylandClientState>>,
    // Kept alive for the handles that the state holds.
    _queue: EventQueue<WaylandClientStatePtr>,
    _event_loop: calloop::EventLoop<'static, ()>,
    _frame_ping_source: calloop::ping::PingSource,
}

impl TestClient {
    fn new() -> Self {
        let (socket, _compositor_end) = UnixStream::pair().expect("socket pair");
        let conn = Connection::from_socket(socket).expect("connection over the socket pair");
        let backend = conn.backend().downgrade();
        let queue = conn.new_event_queue::<WaylandClientStatePtr>();
        let qh = queue.handle();
        let event_loop = calloop::EventLoop::<()>::try_new().expect("event loop");
        let (common, _, _) = LinuxCommon::new(event_loop.get_signal());
        let common = Rc::new(RefCell::new(common));
        let (frame_ping, frame_ping_source) = calloop::ping::make_ping().expect("frame ping");
        let globals = Globals {
            qh: qh.clone(),
            activation: None,
            compositor: wl_compositor::WlCompositor::inert(backend.clone()),
            cursor_shape_manager: None,
            data_device_manager: None,
            primary_selection_manager: None,
            wm_base: xdg_wm_base::XdgWmBase::inert(backend.clone()),
            shm: wl_shm::WlShm::inert(backend.clone()),
            seat: wl_seat::WlSeat::inert(backend.clone()),
            viewporter: None,
            fractional_scale_manager: None,
            decoration_manager: None,
            layer_shell: None,
            kde_blur_manager: None,
            background_effects_manager: None,
            text_input_manager: None,
            gesture_manager: None,
            dialog: None,
            system_bell: None,
            executor: common.borrow().foreground_executor.clone(),
            frame_ping,
        };
        let cursor = Cursor::new(&conn, &globals, 24);
        let state = Rc::new(RefCell::new(WaylandClientState {
            serial_tracker: SerialTracker::new(),
            globals,
            gpu_context: Rc::new(RefCell::new(None)),
            compositor_gpu: None,
            wl_seat: wl_seat::WlSeat::inert(backend.clone()),
            wl_pointer: None,
            pinch_gesture: None,
            pinch_scale: 1.0,
            wl_keyboard: None,
            cursor_shape_device: None,
            data_device: None,
            primary_selection: None,
            text_input: None,
            pre_edit_text: None,
            ime_pre_edit: None,
            composing: false,
            last_ime_cursor_rectangle: None,
            windows: HashMap::default(),
            outputs: HashMap::default(),
            in_progress_outputs: HashMap::default(),
            wl_outputs: HashMap::default(),
            output_globals: HashMap::default(),
            keyboard_layout: LinuxKeyboardLayout::new(UNKNOWN_KEYBOARD_LAYOUT_NAME),
            keymap_state: None,
            compose_state: None,
            drag: DragState {
                data_offer: None,
                window: None,
                position: Point::default(),
                uri_read_generation: 0,
            },
            external_drag: None,
            click: ClickState {
                last_mouse_button: None,
                last_click: Instant::now(),
                last_location: Point::default(),
                current_count: 0,
            },
            repeat: KeyRepeat {
                characters_per_second: 16,
                delay: Duration::from_millis(500),
                current_id: 0,
                current_keycode: None,
            },
            modifiers: Modifiers::default(),
            capslock: Capslock::default(),
            axis_source: AxisSource::Wheel,
            mouse_location: None,
            continuous_scroll_delta: None,
            discrete_scroll_delta: None,
            vertical_modifier: -1.0,
            horizontal_modifier: -1.0,
            scroll_event_received: false,
            enter_token: None,
            button_pressed: None,
            mouse_focused_window: None,
            keyboard_focused_window: None,
            loop_handle: event_loop.handle(),
            cursor_style: None,
            cursor_hidden_window: None,
            clipboard: Clipboard::new(conn.clone(), event_loop.handle()),
            data_offers: Vec::new(),
            primary_data_offer: None,
            cursor,
            startup_activation_token: None,
            graphical_environment: GraphicalEnvironment::default(),
            registrations: Vec::new(),
            common,
            ime_enabled: None,
        }));
        let client = WaylandClientStatePtr(Rc::downgrade(&state));
        let keyboard = wl_keyboard::WlKeyboard::inert(backend);
        Self {
            conn,
            qh,
            keyboard,
            client,
            state,
            _queue: queue,
            _event_loop: event_loop,
            _frame_ping_source: frame_ping_source,
        }
    }

    fn send(&mut self, event: wl_keyboard::Event) {
        <WaylandClientStatePtr as Dispatch<wl_keyboard::WlKeyboard, ()>>::event(
            &mut self.client,
            &self.keyboard,
            event,
            &(),
            &self.conn,
            &self.qh,
        );
    }
}

// The keymap's size counts the NUL that ends it, as a compositor's does.
fn keymap_event(text: &str) -> wl_keyboard::Event {
    let mut file = tempfile::tempfile().expect("temporary file");
    file.write_all(text.as_bytes()).expect("keymap written");
    file.write_all(&[0]).expect("keymap terminated");
    wl_keyboard::Event::Keymap {
        format: WEnum::Value(wl_keyboard::KeymapFormat::XkbV1),
        fd: file.into(),
        size: u32::try_from(text.len() + 1).expect("keymap size fits"),
    }
}

fn german_keymap_text() -> String {
    let context = xkb::Context::new(xkb::CONTEXT_NO_ENVIRONMENT_NAMES);
    xkb::Keymap::new_from_names(
        &context,
        "evdev",
        "pc105",
        "de",
        "",
        None,
        KEYMAP_COMPILE_NO_FLAGS,
    )
    .expect("keymap compiles from names")
    .get_as_string(XKB_KEYMAP_FORMAT_TEXT_V1)
}

#[test]
fn modifiers_before_keymap_leave_state_unchanged() {
    let mut test = TestClient::new();

    test.send(wl_keyboard::Event::Modifiers {
        serial: 1,
        mods_depressed: 1,
        mods_latched: 0,
        mods_locked: 0,
        group: 0,
    });

    let state = test.state.borrow();
    assert_eq!(state.modifiers, Modifiers::default());
}

#[test]
fn keymap_that_fails_to_load_keeps_the_previous_keymap() {
    let mut test = TestClient::new();
    test.send(keymap_event(&german_keymap_text()));
    let compose_before = test
        .state
        .borrow()
        .compose_state
        .as_ref()
        .map(|compose| compose.get_raw_ptr());
    assert!(
        compose_before.is_some(),
        "the first keymap sets a compose state"
    );

    test.send(keymap_event("this is not a keymap"));
    test.send(wl_keyboard::Event::Keymap {
        format: WEnum::Value(wl_keyboard::KeymapFormat::XkbV1),
        fd: tempfile::tempfile().expect("temporary file").into(),
        size: 0,
    });

    let state = test.state.borrow();
    let keymap_state = state
        .keymap_state
        .as_ref()
        .expect("the previous keymap is kept");
    // Keycode 29 is the Y key, which types Z in the German layout.
    assert_eq!(keymap_state.key_get_utf8(Keycode::from(29u32)), "z");
    // Compared by pointer: a new state looks the same as this one until a key is fed.
    assert_eq!(
        state
            .compose_state
            .as_ref()
            .map(|compose| compose.get_raw_ptr()),
        compose_before,
    );
}

fn modifiers_event(mods_depressed: u32) -> wl_keyboard::Event {
    wl_keyboard::Event::Modifiers {
        serial: 0,
        mods_depressed,
        mods_latched: 0,
        mods_locked: 0,
        group: 0,
    }
}

fn repeat_of(test: &TestClient, keycode: Keycode) -> KeyDownEvent {
    test.state
        .borrow()
        .repeat_key_down(keycode)
        .expect("a repeat needs a keymap")
}

#[test]
fn repeat_follows_modifiers_changed_during_it() {
    let mut test = TestClient::new();
    test.send(keymap_event(&german_keymap_text()));
    // Keycode 38 is the A key.
    let keycode = Keycode::from(38u32);

    // Shift is modifier index 0.
    test.send(modifiers_event(1));
    let repeat = repeat_of(&test, keycode);
    assert!(repeat.is_held);
    assert!(repeat.keystroke.modifiers.shift);
    assert_eq!(repeat.keystroke.key_char.as_deref(), Some("A"));

    test.send(modifiers_event(0));
    let repeat = repeat_of(&test, keycode);
    assert!(repeat.is_held);
    assert!(!repeat.keystroke.modifiers.shift);
    assert_eq!(repeat.keystroke.key_char.as_deref(), Some("a"));
}
