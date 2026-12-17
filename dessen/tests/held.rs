//! A Confirm the firmware marks held: the frame it becomes, and an app run
//! through `run` sending the focused row's long press for it.

use dessen::{DSN_EV_CONFIRM, DSN_EV_HELD, DSN_EV_NEXT};
use xpui::{App, InputMask, Key, Modifiers, Screen, Text, View, vstack};
use xpui_dessen::Device;
use xpui_dessen::input::frames;
use xpui_dessen::testing::{self, Op};

const BUTTONS_ONLY: Device = Device {
    width: 480,
    height: 800,
    has_touch: false,
    has_buttons: true,
    has_psram: false,
    hint_height: 40,
};

#[test]
fn a_held_confirm_is_one_long_pressed_confirm_frame_and_only_confirm_is() {
    let (held, count) = frames(DSN_EV_CONFIRM as u32 | DSN_EV_HELD);
    assert_eq!(count, 1);
    assert_eq!(held[0].button, Some(Key::Confirm));
    assert!(held[0].long_pressed, "the mark is read");
    let (plain, _) = frames(DSN_EV_CONFIRM as u32);
    assert!(!plain[0].long_pressed, "an unmarked Confirm is a plain one");
    let (next, _) = frames(DSN_EV_NEXT as u32 | DSN_EV_HELD);
    assert_eq!(next[0].button, Some(Key::Down));
    assert!(!next[0].long_pressed, "a mark on another key is dropped");
}

#[derive(Clone, Copy)]
enum Msg {
    Open,
    Options,
}

/// One server row, as OPDS's: Confirm opens it, a long press its options.
struct Server {
    shown: &'static str,
}

impl Screen for Server {
    type Message = Msg;

    fn body(&self) -> impl View<Msg> {
        let row = Text::new("Gutenberg").on_tap(Msg::Open).focus_ring();
        vstack![0; row.on_long_press(Msg::Options).accepting(InputMask::LONG_PRESS), Text::new(self.shown)]
    }

    fn update(&mut self, message: Msg) {
        self.shown = match message {
            Msg::Open => "catalogue",
            Msg::Options => "options",
        };
    }
}

fn shown_after(event: u32) -> Vec<Op> {
    let _guard = testing::lock();
    testing::reset(BUTTONS_ONLY);
    let backend = xpui_dessen::install();
    testing::events(&[event]);
    xpui_dessen::run(backend, App::new(Server { shown: "-" }));
    testing::take_ops()
}

fn shows(ops: &[Op], words: &str) -> bool {
    ops.iter()
        .any(|op| matches!(op, Op::Text(_, _, text, ..) if text == words))
}

#[test]
fn a_held_confirm_sends_the_focused_rows_long_press_and_a_plain_one_opens_it() {
    let held = shown_after(DSN_EV_CONFIRM as u32 | DSN_EV_HELD);
    assert!(shows(&held, "options") && !shows(&held, "catalogue"));
    let plain = shown_after(DSN_EV_CONFIRM as u32);
    assert!(shows(&plain, "catalogue") && !shows(&plain, "options"));
}
