//! Paint, then continue: a screen shows that it is busy before it blocks.
//!
//! dessen runs a frame when an event arrives, and a call that blocks
//! holds the whole app. So a screen that sets "Connecting" in `update` and
//! makes the call from `tick` needs a frame straight after the panel shows
//! "Connecting", or the call waits for the next key.

use dessen::DSN_EV_CONFIRM;
use xpui::{App, Button, Element, NavigationScreen, Screen, Text, vstack};
use xpui_dessen::testing::{self, Op};
use xpui_dessen::{Device, Installed};

const PORTRAIT: Device = Device {
    width: 480,
    height: 800,
    has_touch: true,
    has_buttons: true,
    hint_height: 0,
};

fn install(device: Device) -> Installed {
    testing::reset(device);
    xpui_dessen::install()
}

fn shows(ops: &[Op], label: &str) -> bool {
    ops.iter()
        .any(|op| matches!(op, Op::Text(_, _, text, _, _) if text == label))
}

/// A catalog that connects when opened: "Connecting" first, then the feed.
struct Catalog {
    state: &'static str,
    fetching: bool,
}

#[derive(Clone, Copy)]
enum Msg {
    Open,
    Fetch,
}

impl Screen for Catalog {
    type Message = Msg;

    fn body(&self) -> impl Element<Msg> {
        NavigationScreen::new(vstack![0; Text::new(self.state)])
    }

    fn update(&mut self, message: Msg) {
        match message {
            Msg::Open => {
                self.state = "Connecting";
                self.fetching = true;
            }
            // Where the call that blocks would be.
            Msg::Fetch => {
                self.state = "Feed";
                self.fetching = false;
            }
        }
    }

    fn tick(&self) -> Option<Msg> {
        self.fetching.then_some(Msg::Fetch)
    }

    fn on_key(&self, key: Button) -> Option<Msg> {
        (key == Button::Confirm).then_some(Msg::Open)
    }
}

/// One key: "Connecting" reaches the panel, and the fetch follows it with no
/// second event.
#[test]
fn a_frame_that_painted_is_followed_by_one_that_can_continue() {
    let _guard = testing::lock();
    let backend = install(PORTRAIT);
    testing::events(&[DSN_EV_CONFIRM as u32]);
    let app = App::new(Catalog {
        state: "Catalogs",
        fetching: false,
    });
    xpui_dessen::run(backend, app);

    let ops = testing::take_ops();
    let frames: Vec<&[Op]> = ops.split(|op| *op == Op::Refresh).collect();
    let connecting = frames.iter().position(|frame| shows(frame, "Connecting"));
    let feed = frames.iter().position(|frame| shows(frame, "Feed"));
    assert!(connecting.is_some(), "Connecting reached the panel");
    assert_eq!(
        feed,
        connecting.map(|index| index + 1),
        "the fetch ran straight after, without another event"
    );
}
