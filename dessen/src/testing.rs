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

/// What the board knows beyond its screen: its books, clock and battery.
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

/// The doubles themselves, with dessen's signatures.
pub(crate) mod calls {
    #![allow(clippy::too_many_arguments)]
    use super::{Op, glyph_width, line_height, state};
    use std::string::String;

    fn record(op: Op) {
        state().ops.push(op);
    }

    /// Copies `answer` into `out` and answers how much fit, or -1 if empty.
    fn answer(answer: &[u8], out: &mut [u8]) -> i32 {
        if answer.is_empty() {
            return -1;
        }
        let len = answer.len().min(out.len());
        out[..len].copy_from_slice(&answer[..len]);
        len as i32
    }

    pub(crate) fn dsn_recent_shelf(first: u32, _count: i32, out: &mut [u8]) -> i32 {
        let shelf = state().board.shelf.clone();
        let lines: std::vec::Vec<&str> = shelf.lines().skip(first as usize).collect();
        match lines.is_empty() {
            true if first == 0 => -1,
            true => 0,
            false => answer(lines.join("\n").as_bytes(), out),
        }
    }

    pub(crate) fn dsn_recents(out: &mut [u8]) -> i32 {
        let shelf = state().board.shelf.clone();
        answer(shelf.as_bytes(), out)
    }

    pub(crate) fn dsn_book_progress(_path: &[u8]) -> i32 {
        state().board.progress
    }

    pub(crate) fn dsn_book_cover(_path: &[u8], _height: i32, out: &mut [u8]) -> i32 {
        let cover = state().board.cover.clone();
        answer(&cover, out)
    }

    pub(crate) fn dsn_clock(out: &mut [u8]) -> i32 {
        let Some((hour, minute)) = state().board.clock else {
            return -1;
        };
        let time = [0xea, 0x07, 11, 24, hour, minute, 0, 0];
        answer(&time, out)
    }

    pub(crate) fn dsn_battery() -> i32 {
        state().board.battery
    }

    pub(crate) fn dsn_screen() -> u32 {
        let device = state().device;
        (device.width as u32) << 16 | device.height as u32 & 0xffff
    }

    pub(crate) fn dsn_device(info: &mut [u8]) -> u32 {
        let device = state().device;
        if info.len() < 20 {
            return 0;
        }
        info[18] = device.has_touch.into();
        info[19] = device.has_buttons.into();
        if info.len() < 24 {
            return 20;
        }
        info[22..24].copy_from_slice(&(device.hint_height as u16).to_le_bytes());
        24
    }

    pub(crate) fn dsn_button_hints(labels: &[u8]) -> i32 {
        let text = String::from_utf8_lossy(labels);
        let mut lines = text.split('\n').map(String::from);
        let hints = core::array::from_fn(|_| lines.next().unwrap_or_default());
        record(Op::Hints(hints));
        0
    }

    pub(crate) fn dsn_wait_event() -> u32 {
        let mut state = state();
        if state.events.is_empty() {
            0
        } else {
            state.events.remove(0)
        }
    }

    pub(crate) fn dsn_refresh() {
        record(Op::Refresh);
    }

    #[cfg(feature = "inspect")]
    pub(crate) fn dsn_describe(x: i32, y: i32, w: i32, h: i32, report: &[u8]) -> i32 {
        record(Op::Describe(
            x,
            y,
            w,
            h,
            String::from_utf8_lossy(report).into_owned(),
        ));
        0
    }

    pub(crate) fn dsn_set_clip(x: i32, y: i32, w: i32, h: i32) -> i32 {
        record(Op::Clip(x, y, w, h));
        0
    }

    pub(crate) fn dsn_clear() {
        record(Op::Clear);
    }

    pub(crate) fn dsn_fill(x: i32, y: i32, w: i32, h: i32, color: i32) {
        record(Op::Fill(x, y, w, h, color));
    }

    pub(crate) fn dsn_fill_round(
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        color: i32,
        radius: i32,
        _corners: i32,
    ) {
        record(Op::FillRound(x, y, w, h, color, radius));
    }

    #[allow(clippy::too_many_arguments, reason = "dessen's own signature")]
    pub(crate) fn dsn_stroke(
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        color: i32,
        width: i32,
        radius: i32,
        _corners: i32,
    ) {
        record(Op::Stroke(x, y, w, h, color, width, radius));
    }

    pub(crate) fn dsn_line(x0: i32, y0: i32, x1: i32, y1: i32, width: i32, _color: i32) {
        record(Op::Line(x0, y0, x1, y1, width));
    }

    pub(crate) fn dsn_text_box(
        x: i32,
        y: i32,
        _w: i32,
        _h: i32,
        s: &[u8],
        font: i32,
        _align: i32,
        _max_lines: i32,
        flags: i32,
    ) -> i32 {
        record(Op::Text(
            x,
            y,
            String::from_utf8_lossy(s).into_owned(),
            font,
            flags,
        ));
        0
    }

    pub(crate) fn dsn_measure_text(s: &[u8], font: i32, _flags: i32) -> u32 {
        let chars = String::from_utf8_lossy(s).chars().count() as i32;
        ((chars * glyph_width(font)) as u32) << 16 | line_height(font) as u32
    }

    pub(crate) fn dsn_line_height(font: i32) -> i32 {
        line_height(font)
    }

    pub(crate) fn dsn_bitmap(
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        data: &[u8],
        _bw: i32,
        _bh: i32,
        format: i32,
        _mode: i32,
        color: i32,
        _rotation: i32,
    ) -> i32 {
        record(Op::Bitmap(x, y, w, h, data.to_vec(), format, color));
        0
    }
}
