//! Host doubles for dessen's calls, so the backend runs and is tested off the VM.
//!
//! Off `riscv32` there is no VM, and the backend takes dessen's calls from
//! here instead: each records an [`Op`] and answers from a scripted [`Device`]
//! and a queue of events. Measurements are fixed per font, so a test can
//! predict every coordinate: a glyph is [`glyph_width`] wide and a line is
//! [`line_height`] tall.
//!
//! `xpui`'s host is one per process and tests run on threads, so a test holds
//! [`lock`] for its whole body, then calls [`reset`].

extern crate std;

use std::string::String;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::vec::Vec;

use dessen::{DSN_FONT_BODY, DSN_FONT_SMALL};

use crate::{Backend, Device, Installed};

/// One recorded call, with its arguments in dessen's safe-area coordinates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    /// `dsn_clear`.
    Clear,
    /// `dsn_fill`: x, y, width, height, colour.
    Fill(i32, i32, i32, i32, i32),
    /// `dsn_fill_round`: x, y, width, height, colour, radius.
    FillRound(i32, i32, i32, i32, i32, i32),
    /// `dsn_stroke`: x, y, width, height, colour, line width, radius.
    Stroke(i32, i32, i32, i32, i32, i32, i32),
    /// `dsn_line`: from x, from y, to x, to y, width.
    Line(i32, i32, i32, i32, i32),
    /// `dsn_text_box`: x, y, the text, font, flags.
    Text(i32, i32, String, i32, i32),
    /// `dsn_bitmap`: x, y, width, height, the bytes passed, format, colour.
    Bitmap(i32, i32, i32, i32, Vec<u8>, i32, i32),
    /// dessen's `image::draw`: the path, and x, y, where the picture's
    /// top-left corner goes.
    Image(String, i32, i32),
    /// `dsn_back_button`: x, y, width, height; a width of 0 is none.
    BackButton(i32, i32, i32, i32),
    /// `dsn_refresh`.
    Refresh,
    /// `dsn_set_clip`: x, y, width, height; a negative width lifts the clip.
    Clip(i32, i32, i32, i32),
    /// `dsn_button_hints`: back, confirm, previous, next.
    Hints([String; 4]),
    /// `dsn_describe` (`inspect` feature): x, y, width, height, the report.
    #[cfg(feature = "inspect")]
    Describe(i32, i32, i32, i32, String),
}

struct State {
    device: Device,
    events: Vec<u32>,
    ops: Vec<Op>,
    board: Board,
}

/// What the board knows beyond its screen: its books, pictures, clock and
/// battery.
///
/// Empty by default, as a board with no books, no clock and no battery
/// reading answers. Set with [`board`]; [`reset`] empties it again.
#[derive(Clone, Debug)]
pub struct Board {
    /// The shelf, as `dsn_recent_shelf` answers it: "path\ttitle\tauthor"
    /// records, one a line. Empty means the firmware has no shelf, and the
    /// first page falls back to `dsn_recents`, which answers the same.
    pub shelf: String,
    /// What `dsn_book_progress` answers for every book; negative is unknown.
    pub progress: i32,
    /// What `dsn_book_cover` writes: `{u16 width, u16 height}` then the bits;
    /// empty is no cover.
    pub cover: Vec<u8>,
    /// The width and height of the 1-bit BMP every path holds, as its
    /// header gives them to `dsn_fs_read_at` and dessen's `image::draw`
    /// draws it; `None` is no file. A width of 0 is no BMP, past 4,096 one
    /// too wide.
    pub image: Option<(i32, i32)>,
    /// The time, hour and minute; `None` is a clock that was never set.
    pub clock: Option<(u8, u8)>,
    /// What `dsn_battery` answers; negative is unknown.
    pub battery: i32,
}

impl Board {
    /// A board that knows nothing: `const`, for the shared state's start.
    const EMPTY: Board = Board {
        shelf: String::new(),
        progress: -1,
        cover: Vec::new(),
        image: None,
        clock: None,
        battery: -1,
    };
}

impl Default for Board {
    fn default() -> Self {
        Board::EMPTY
    }
}

static STATE: Mutex<State> = Mutex::new(State {
    device: Device {
        width: 480,
        height: 800,
        has_touch: true,
        has_buttons: true,
        has_psram: false,
        hint_height: 0,
    },
    events: Vec::new(),
    ops: Vec::new(),
    board: Board::EMPTY,
});
static TEST: Mutex<()> = Mutex::new(());

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A backend for `device` that is not installed, for a test that calls the
/// host directly.
///
/// Only off `riscv32`, like the rest of this module: code that reaches for it
/// does not build for a device, where an app draws only through its views.
pub fn backend(device: Device) -> Backend {
    Backend::new(device)
}

/// The backend behind `installed`, for a test that reads what the app was
/// given or calls the host it runs on.
pub fn installed(installed: Installed) -> &'static Backend {
    installed.backend
}

/// Serialises tests that use the doubles or install a host.
///
/// Hold it for the whole test; a failed test does not poison it for the next
/// one.
pub fn lock() -> MutexGuard<'static, ()> {
    TEST.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Starts over: `device` is what the next [`Device::read`] sees, and the
/// recorded calls and queued events are dropped.
pub fn reset(device: Device) {
    let mut state = state();
    state.device = device;
    state.events.clear();
    state.ops.clear();
    state.board = Board::EMPTY;
}

/// What the board answers about its books, clock and battery until the next
/// [`reset`].
pub fn board(board: Board) {
    state().board = board;
}

/// Queues events for `dsn_wait_event`, in order.
///
/// Once they run out it answers 0, which ends [`crate::run`].
pub fn events(events: &[u32]) {
    state().events.extend_from_slice(events);
}

/// Takes every call recorded since the last take.
pub fn take_ops() -> Vec<Op> {
    core::mem::take(&mut state().ops)
}

/// The width of one glyph in `font`, as the double measures it.
pub fn glyph_width(font: i32) -> i32 {
    match font {
        DSN_FONT_SMALL => 8,
        DSN_FONT_BODY => 10,
        _ => 14,
    }
}

/// The height of a line in `font`, as the double measures it.
pub fn line_height(font: i32) -> i32 {
    match font {
        DSN_FONT_SMALL => 16,
        DSN_FONT_BODY => 20,
        _ => 28,
    }
}

pub(crate) mod calls;
