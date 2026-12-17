//! The bar's way back, told to dessen with `dsn_back_button` so the
//! firmware takes a tap there as Back, also while a call blocks.
#![cfg(feature = "touch")]

use dessen::{DSN_EV_BACK, DSN_EV_CONFIRM};
use xpui::host::InputSource;
use xpui::{App, Key, NavigationScreen, Rect, Screen, Text, View, present, vstack};
use xpui_dessen::testing::{self, Op};
use xpui_dessen::{Device, Installed};

const PORTRAIT: Device = Device {
    width: 480,
    height: 800,
    has_touch: true,
    has_buttons: true,
    has_psram: false,
    hint_height: 0,
};

fn install(device: Device) -> Installed {
    testing::reset(device);
    xpui_dessen::install()
}

/// The rects told, in order.
fn told(ops: &[Op]) -> Vec<(i32, i32, i32, i32)> {
    let rect = |op: &Op| match op {
        Op::BackButton(x, y, width, height) => Some((*x, *y, *width, *height)),
        _ => None,
    };
    ops.iter().filter_map(rect).collect()
}

/// A root screen that pushes a second on Confirm; Back pops it.
struct Root;

impl Screen for Root {
    type Message = ();

    fn body(&self) -> impl View<()> {
        NavigationScreen::new(vstack![0; Text::new("Root")]).title("Root")
    }

    fn update(&mut self, _: ()) {
        present(Pushed);
    }

    fn on_key(&self, key: Key) -> Option<()> {
        (key == Key::Confirm).then_some(())
    }
}

struct Pushed;

impl Screen for Pushed {
    type Message = ();

    fn body(&self) -> impl View<()> {
        NavigationScreen::new(vstack![0; Text::new("Pushed")]).title("Pushed")
    }

    fn update(&mut self, _: ()) {}
}

#[test]
fn the_backend_tells_dessen_the_rect() {
    let _guard = testing::lock();
    let backend = testing::installed(install(PORTRAIT));
    backend.back_button(Rect::new(0, 0, 96, 57));
    backend.back_button(Rect::default());
    assert_eq!(
        testing::take_ops(),
        vec![Op::BackButton(0, 0, 96, 57), Op::BackButton(0, 0, 0, 0)]
    );
}

#[test]
fn a_pushed_screen_tells_its_way_back_and_the_root_again_none() {
    let _guard = testing::lock();
    let backend = install(PORTRAIT);
    testing::events(&[DSN_EV_CONFIRM as u32, DSN_EV_BACK as u32]);
    xpui_dessen::run(backend, App::new(Root));
    let told = told(&testing::take_ops());
    // The root is painted first and tells nothing; the pushed screen's
    // way back reaches from the panel's corner down to its rule; back on
    // the root, none.
    assert_eq!(told.len(), 2, "{told:?}");
    let (x, y, width, height) = told[0];
    assert_eq!((x, y), (0, 0));
    assert!(width > 0 && height > 0, "{told:?}");
    assert_eq!(told[1], (0, 0, 0, 0));
}
