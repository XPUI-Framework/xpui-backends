//! The doubles themselves, with dessen's signatures.

#![allow(clippy::too_many_arguments)]
use std::string::String;

use dessen::{DSN_ERR_IO, Error};

use super::{Op, glyph_width, line_height, state};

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

pub(crate) fn dsn_back_button(x: i32, y: i32, width: i32, height: i32) -> i32 {
    record(Op::BackButton(x, y, width, height));
    0
}

/// The board's picture as far as a BMP's header gives its size: the width
/// at 18 and the height at 22, negative as the converter writes it
/// (top-down). No picture is no file.
pub(crate) fn dsn_fs_read_at(_path: &[u8], offset: u32, out: &mut [u8]) -> i32 {
    let Some((width, height)) = state().board.image else {
        return DSN_ERR_IO;
    };
    let mut head = [0; 26];
    head[..2].copy_from_slice(b"BM");
    head[18..22].copy_from_slice(&width.to_le_bytes());
    head[22..].copy_from_slice(&(-height).to_le_bytes());
    let from = usize::try_from(offset).map_or(head.len(), |at| at.min(head.len()));
    answer(&head[from..], out).max(0)
}

/// dessen's `image::draw`, answering as it does from the board's picture:
/// no file, no BMP (a width of 0) and one wider than 4,096 pixels.
pub(crate) fn image_draw(path: &[u8], x: i32, y: i32) -> Result<(), Error> {
    let path = String::from_utf8_lossy(path).into_owned();
    record(Op::Image(path, x, y));
    match state().board.image {
        None => Err(Error::Io),
        Some((width, _)) if width <= 0 => Err(Error::Format),
        Some((width, _)) if width > 4096 => Err(Error::TooBig),
        Some(_) => Ok(()),
    }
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
pub(crate) fn dsn_describe(x: i32, y: i32, width: i32, height: i32, report: &[u8]) -> i32 {
    record(Op::Describe(
        x,
        y,
        width,
        height,
        String::from_utf8_lossy(report).into_owned(),
    ));
    0
}

pub(crate) fn dsn_set_clip(x: i32, y: i32, width: i32, height: i32) -> i32 {
    record(Op::Clip(x, y, width, height));
    0
}

pub(crate) fn dsn_clear() {
    record(Op::Clear);
}

pub(crate) fn dsn_fill(x: i32, y: i32, width: i32, height: i32, color: i32) {
    record(Op::Fill(x, y, width, height, color));
}

pub(crate) fn dsn_fill_round(
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    color: i32,
    radius: i32,
    _corners: i32,
) {
    record(Op::FillRound(x, y, width, height, color, radius));
}

#[allow(clippy::too_many_arguments, reason = "dessen's own signature")]
pub(crate) fn dsn_stroke(
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    color: i32,
    line_width: i32,
    radius: i32,
    _corners: i32,
) {
    record(Op::Stroke(x, y, width, height, color, line_width, radius));
}

pub(crate) fn dsn_line(x0: i32, y0: i32, x1: i32, y1: i32, width: i32, _color: i32) {
    record(Op::Line(x0, y0, x1, y1, width));
}

pub(crate) fn dsn_text_box(
    x: i32,
    y: i32,
    _w: i32,
    _h: i32,
    text: &[u8],
    font: i32,
    _align: i32,
    _max_lines: i32,
    flags: i32,
) -> i32 {
    record(Op::Text(
        x,
        y,
        String::from_utf8_lossy(text).into_owned(),
        font,
        flags,
    ));
    0
}

pub(crate) fn dsn_measure_text(text: &[u8], font: i32, _flags: i32) -> u32 {
    let chars = String::from_utf8_lossy(text).chars().count() as i32;
    ((chars * glyph_width(font)) as u32) << 16 | line_height(font) as u32
}

pub(crate) fn dsn_line_height(font: i32) -> i32 {
    line_height(font)
}

pub(crate) fn dsn_bitmap(
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    data: &[u8],
    _bw: i32,
    _bh: i32,
    format: i32,
    _mode: i32,
    color: i32,
    _rotation: i32,
) -> i32 {
    record(Op::Bitmap(
        x,
        y,
        width,
        height,
        data.to_vec(),
        format,
        color,
    ));
    0
}
