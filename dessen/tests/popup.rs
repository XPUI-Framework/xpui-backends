//! A popup shown from `update`: on the panel before the work that blocks,
//! and gone with the screen painted after it.

use std::cell::RefCell;

use dessen::{DSN_EV_CONFIRM, DSN_TEXT_INVERTED};
use xpui::{App, Key, NavigationScreen, Popup, Screen, Text, View};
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

thread_local! {
    /// What had been sent to dessen when the work began.
    static AT_WORK: RefCell<Vec<Op>> = const { RefCell::new(Vec::new()) };
}

fn install(device: Device) -> Installed {
    testing::reset(device);
    xpui_dessen::install()
}

/// A book that downloads on Confirm, with "Downloading" up meanwhile.
struct Book {
    saved: bool,
}

impl Screen for Book {
    type Message = ();

    fn body(&self) -> impl View<()> {
        NavigationScreen::new(Text::new(if self.saved { "Read" } else { "Download" }))
    }

    fn update(&mut self, _message: ()) {
        let popup = Popup::new("Downloading").show();
        // Where the call that blocks would be.
        AT_WORK.with(|ops| *ops.borrow_mut() = testing::take_ops());
        self.saved = true;
        popup.hide();
    }

    fn on_key(&self, key: Key) -> Option<()> {
        (key == Key::Confirm).then_some(())
    }
}

/// The popup is drawn over the screen as it was, nothing cleared, and
/// refreshed before the work begins; the next frame clears the panel and
/// shows the outcome.
#[test]
fn a_popup_reaches_the_panel_before_the_work_and_the_next_frame_clears_it() {
    let _guard = testing::lock();
    let backend = install(PORTRAIT);
    testing::events(&[DSN_EV_CONFIRM as u32]);
    xpui_dessen::run(backend, App::new(Book { saved: false }));
    let after = testing::take_ops();
    let before = AT_WORK.with(|ops| ops.take());
    let frame = before[..before.len().saturating_sub(1)]
        .iter()
        .rposition(|op| *op == Op::Refresh)
        .map_or(0, |index| index + 1);
    let drawn: Vec<&Op> = before[frame..].iter().filter(|op| !is_report(op)).collect();
    assert!(
        matches!(
            drawn.as_slice(),
            [
                Op::FillRound(..),
                Op::FillRound(..),
                Op::Text(_, _, text, _, flags),
                Op::Refresh,
            ] if text == "Downloading" && flags & DSN_TEXT_INVERTED != 0
        ),
        "over the screen as it was, nothing cleared, and refreshed: {before:?}"
    );
    assert_eq!(
        after.first(),
        Some(&Op::Clear),
        "the next frame starts clear"
    );
    let shows = |label: &str| {
        after
            .iter()
            .any(|op| matches!(op, Op::Text(_, _, text, _, _) if text == label))
    };
    assert!(shows("Read") && !shows("Downloading"), "{after:?}");
}

/// A report for tests, not a draw.
fn is_report(op: &Op) -> bool {
    #[cfg(feature = "inspect")]
    if matches!(op, Op::Describe(..)) {
        return true;
    }
    let _ = op;
    false
}
