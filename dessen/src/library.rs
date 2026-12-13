//! The reader's books: the recents shelf, covers as [`xpui::Image`]s, and
//! pictures from the card.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use dessen::{DSN_IMAGE_BOX_MAX, DSN_IMAGE_CENTER, DSN_SHELF_PAGE_MAX, DSN_SHELF_RECORD_MAX};
use xpui::{Image, Pen, Rect};

use crate::calls::{
    dsn_book_cover, dsn_book_progress, dsn_image_draw, dsn_recent_shelf, dsn_recents,
};

/// One book on the shelf.
pub struct Book {
    /// Where it is on the SD card, to open it.
    pub path: String,
    /// Its title.
    pub title: String,
    /// Its author; empty when unknown.
    pub author: String,
    /// How much of it is read, 0 to 100; `None` when unknown.
    pub percent: Option<u32>,
}

/// The books `start..start + count` of the shelf (recently opened, then
/// recently added), or `None` when there are none there. Firmware without
/// the shelf answers its recents instead, for the first page.
pub fn shelf(start: u32, count: usize) -> Option<Vec<Book>> {
    let count = count.clamp(1, DSN_SHELF_PAGE_MAX as usize);
    let mut records = vec![0u8; count * DSN_SHELF_RECORD_MAX as usize];
    let mut len = dsn_recent_shelf(start, count as i32, &mut records);
    if len < 0 && start == 0 {
        len = dsn_recents(&mut records);
    }
    let len = usize::try_from(len)
        .ok()
        .filter(|len| *len > 0)?
        .min(records.len());
    let books: Vec<Book> = records[..len]
        .split(|byte| *byte == b'\n')
        .filter_map(book)
        .take(count)
        .collect();
    (!books.is_empty()).then_some(books)
}

/// The book in one "path\ttitle\tauthor\t..." record; `None` without a path
/// or a title.
fn book(record: &[u8]) -> Option<Book> {
    let mut fields = record.split(|byte| *byte == b'\t').map(text);
    let path = fields.next()?;
    let title = fields.next()?;
    let author = fields.next().unwrap_or_default();
    if !path.starts_with('/') {
        return None;
    }
    let percent = u32::try_from(dsn_book_progress(path.as_bytes()))
        .ok()
        .filter(|percent| *percent <= 100);
    Some(Book {
        path,
        title,
        author,
        percent,
    })
}

/// A field as text, up to its first byte that is not UTF-8. The firmware
/// sends UTF-8; this keeps a damaged title readable without the lossy
/// decoder, which costs its weight in code.
fn text(field: &[u8]) -> String {
    let valid = match core::str::from_utf8(field) {
        Ok(text) => text,
        Err(error) => core::str::from_utf8(&field[..error.valid_up_to()]).unwrap_or_default(),
    };
    String::from(valid)
}

/// The cover of the book at `path`, `height` pixels tall, in a buffer of at
/// most `max` bytes; `None` when it has none or the board cannot decode one.
///
/// The buffer is only as big as a cover three quarters as wide as it is
/// tall: book covers are narrower (2:3 is the norm), and a wider one is
/// refused rather than paid for by every cover. The image is made in the
/// buffer it was read into, so a cover never needs room for two copies of
/// itself.
pub fn cover(path: &str, height: i32, max: usize) -> Option<Image> {
    const HEADER: usize = 4;
    let tall = usize::try_from(height).ok()?;
    let wide = tall * 3 / 4;
    let mut data = vec![0u8; (HEADER + wide.div_ceil(8) * tall).min(max)];
    let len = dsn_book_cover(path.as_bytes(), height, &mut data);
    let len = usize::try_from(len).ok()?.min(data.len());
    // dsn_book_cover answers {u16 width, u16 height}, then the bits.
    let [width_low, width_high, height_low, height_high, ..] = data[..len] else {
        return None;
    };
    let width = i32::from(u16::from_le_bytes([width_low, width_high]));
    let height = i32::from(u16::from_le_bytes([height_low, height_high]));
    if width == 0 || height == 0 {
        return None;
    }
    let rows = (width as usize).div_ceil(8) * height as usize;
    if HEADER + rows > len {
        return None;
    }
    data.copy_within(HEADER..HEADER + rows, 0);
    data.truncate(rows);
    // dessen's set bit is ink; xpui's clear bit is.
    for byte in &mut data {
        *byte = !*byte;
    }
    data.shrink_to_fit();
    Some(Image::owned(data, width, height))
}

/// Draws the JPEG or PNG at `path` on the card into `area`, while a
/// [`Canvas`](xpui::Canvas) draws.
///
/// Only a canvas's drawing has a `pen` to pass. The picture is fitted to
/// `area` keeping its shape, centred, dithered to one bit, its white painted
/// white, and cut to the canvas as the pen's own drawing is.
///
/// The board decodes it into its own memory, never the app's, and keeps the
/// last picture it drew, so drawing the same one again is cheap: show one
/// picture a screen. `false` when there is no such file, it is not an image
/// the board reads, `area` is empty or past `DSN_IMAGE_BOX_MAX`, or the board
/// has no memory for it just then: draw something in its place.
pub fn draw_image(pen: &Pen, path: &[u8], area: Rect) -> bool {
    let _ = pen;
    let fits = 1..=DSN_IMAGE_BOX_MAX;
    if !fits.contains(&area.width()) || !fits.contains(&area.height()) {
        return false;
    }
    let (x, y) = (area.x(), area.y());
    dsn_image_draw(path, x, y, area.width(), area.height(), DSN_IMAGE_CENTER) >= 0
}
