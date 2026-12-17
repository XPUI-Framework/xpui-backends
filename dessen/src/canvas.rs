//! Painting and measuring: [`Surface`] and [`TextMetrics`] over dessen's
//! drawing calls, which the firmware forwards to FreeInkUI's `DrawTarget`.

use dessen::{
    DSN_ALIGN_LEFT, DSN_BITMAP_CENTER, DSN_BITMAP_MASK, DSN_BLACK, DSN_CORNERS_ALL, DSN_DARK_GRAY,
    DSN_FONT_BODY, DSN_FONT_SMALL, DSN_FONT_TITLE, DSN_LIGHT_GRAY, DSN_SCRIM, DSN_TEXT_BOLD,
    DSN_TEXT_INVERTED, DSN_WHITE,
};
use xpui::host::{FontId, FontRole, FontStyle, IconRef, Ink, Shape, Surface, TextMetrics};
use xpui::{Point, Rect, Size};

use crate::Backend;
use crate::calls::{
    dsn_bitmap, dsn_clear, dsn_fill, dsn_fill_round, dsn_line, dsn_line_height, dsn_measure_text,
    dsn_screen, dsn_set_clip, dsn_stroke, dsn_text_box,
};

/// The dessen font a [`FontId`] stands for.
///
/// Ids are dessen's font numbers plus one, so that none is `0`, which means
/// "none". The firmware's faces are fixed for a build and an app cannot load
/// its own, so a constant id names the same bytes for the app's whole life.
fn dessen_font(font: FontId) -> i32 {
    (font.0 - 1).clamp(DSN_FONT_SMALL, DSN_FONT_TITLE)
}

/// The dessen text flags for a style. Bold is the one dessen draws; an italic
/// asks the firmware for its upright face rather than nothing.
fn text_flags(style: FontStyle) -> i32 {
    if matches!(style, FontStyle::Bold | FontStyle::BoldItalic) {
        DSN_TEXT_BOLD
    } else {
        0
    }
}

/// The dessen paint for an ink. Grey is FreeInkUI's light dither, the one
/// `fill_rect_dither` uses for `light`, and so is light grey: dessen's
/// light grey is CrossPoint's `LightGray` already.
fn paint(ink: Ink) -> i32 {
    match ink {
        Ink::Black => DSN_BLACK,
        Ink::White => DSN_WHITE,
        Ink::Grey | Ink::LightGrey => DSN_LIGHT_GRAY,
    }
}

/// A shape's rect and radius as dessen takes them: the radius travels in a
/// byte, so a circle wider than 510 pixels is drawn slightly squarer.
fn rounded(rect: Rect, shape: Shape) -> (Rect, i32) {
    let (area, radius) = shape.fit(rect);
    (area, radius.min(255))
}

/// A text call: one line, top-left at `origin`, in dessen's flags.
#[inline(never)]
fn text(origin: Point, text: &str, font: FontId, flags: i32) {
    // Top-left, as dessen's text box is: no baseline to convert. Width and
    // height 0 ask for the rest of the line and one line's height.
    dsn_text_box(
        origin.x,
        origin.y,
        0,
        0,
        text.as_bytes(),
        dessen_font(font),
        DSN_ALIGN_LEFT,
        1,
        flags,
    );
}

#[inline(never)]
fn fill(rect: Rect, color: i32) {
    dsn_fill(
        rect.origin.x,
        rect.origin.y,
        rect.size.width,
        rect.size.height,
        color,
    );
}

/// The most a report for `dsn_describe` takes, in bytes: `DSN_DESCRIBE_MAX`.
#[cfg(feature = "inspect")]
pub(crate) const REPORT_MAX: usize = 512;

/// A report for `dsn_describe`: "kind\nlabel\nkey=value...", at most
/// `DSN_DESCRIBE_MAX` bytes. A label's or value's line breaks and other control
/// bytes become spaces (a report is lines), and each is cut, on a character
/// boundary, to what the runner takes; properties that do not fit are left
/// out, and a report whose kind and label alone do not fit is not sent.
#[cfg(feature = "inspect")]
pub(crate) fn report<'a>(
    buf: &'a mut [u8; REPORT_MAX],
    kind: &str,
    label: &str,
    props: &[(&str, &str)],
) -> Option<&'a [u8]> {
    /// Appends `text`, cut to `limit` bytes, its control bytes made spaces.
    fn put(buf: &mut [u8], at: &mut usize, text: &str, limit: usize) -> bool {
        let mut end = text.len().min(limit);
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        let bytes = &text.as_bytes()[..end];
        if *at + bytes.len() > buf.len() {
            return false;
        }
        for (slot, &byte) in buf[*at..].iter_mut().zip(bytes) {
            *slot = if byte < 0x20 || byte == 0x7f {
                b' '
            } else {
                byte
            };
        }
        *at += bytes.len();
        true
    }
    /// Appends one separator byte.
    fn mark(buf: &mut [u8], at: &mut usize, byte: u8) -> bool {
        let Some(slot) = buf.get_mut(*at) else {
            return false;
        };
        *slot = byte;
        *at += 1;
        true
    }
    let mut at = 0;
    let fits =
        put(buf, &mut at, kind, 24) && mark(buf, &mut at, b'\n') && put(buf, &mut at, label, 200);
    if !fits {
        return None;
    }
    for (key, value) in props.iter().take(16) {
        let start = at;
        let whole = mark(buf, &mut at, b'\n')
            && put(buf, &mut at, key, 24)
            && mark(buf, &mut at, b'=')
            && put(buf, &mut at, value, 100);
        if !whole {
            at = start;
            break;
        }
    }
    Some(&buf[..at])
}

impl Surface for Backend {
    #[cfg(feature = "inspect")]
    fn describe(&self, kind: &str, rect: Rect, label: &str, props: &[(&str, &str)]) {
        let mut buf = self.report.borrow_mut();
        if let Some(bytes) = report(&mut buf, kind, label, props) {
            let (origin, size) = (rect.origin, rect.size);
            crate::calls::dsn_describe(origin.x, origin.y, size.width, size.height, bytes);
        }
    }

    fn screen_size(&self) -> Size {
        // The safe area, not the panel: dessen's coordinates start inside it.
        let packed = dsn_screen();
        Size::new((packed >> 16) as i32, (packed & 0xffff) as i32)
    }

    fn clear(&self) {
        dsn_clear();
    }

    fn draw_text(&self, origin: Point, text: &str, font: FontId, style: FontStyle) {
        self::text(origin, text, font, text_flags(style));
    }

    fn fill_rect(&self, rect: Rect, black: bool) {
        fill(rect, if black { DSN_BLACK } else { DSN_WHITE });
    }

    fn stroke_rect(&self, rect: Rect) {
        let (origin, size) = (rect.origin, rect.size);
        dsn_stroke(
            origin.x,
            origin.y,
            size.width,
            size.height,
            DSN_BLACK,
            1,
            0,
            0,
        );
    }

    fn draw_line(&self, from: Point, to: Point) {
        dsn_line(from.x, from.y, to.x, to.y, 1, DSN_BLACK);
    }

    fn fill_rect_dither(&self, rect: Rect, light: bool) {
        // FreeInkUI's gray paints are its dither patterns on a 1-bit panel.
        fill(rect, if light { DSN_LIGHT_GRAY } else { DSN_DARK_GRAY });
    }

    fn scrim(&self, rect: Rect) {
        // Light-gray ink over what is there. Whether the background shows
        // through is the firmware's renderer's; see docs/coverage.md.
        fill(rect, DSN_SCRIM);
    }

    fn set_clip(&self, rect: Option<Rect>) {
        // The firmware clips to the target and to the safe area; a negative
        // width lifts the clip. A refused clip leaves drawing unclipped, which
        // is all a target without clipping could do anyway.
        let _ = match rect {
            Some(clip) => dsn_set_clip(
                clip.origin.x,
                clip.origin.y,
                clip.size.width.max(0),
                clip.size.height.max(0),
            ),
            None => dsn_set_clip(0, 0, -1, -1),
        };
    }

    fn draw_image(&self, origin: Point, data: &[u8], size: Size) {
        if size.width <= 0 || size.height <= 0 {
            return;
        }
        let bytes = (size.width as usize).div_ceil(8) * size.height as usize;
        let Some(data) = data.get(..bytes) else {
            return; // shorter than the size it claims: refused whole
        };
        // `xpui`'s bit 0 is ink, which is dessen's mask format: drawn straight
        // from the app's bytes, with no copy. Only ink is painted, as with
        // every dessen bitmap.
        let (width, height) = (size.width, size.height);
        dsn_bitmap(
            origin.x,
            origin.y,
            width,
            height,
            data,
            width,
            height,
            DSN_BITMAP_MASK,
            DSN_BITMAP_CENTER,
            DSN_BLACK,
            0,
        );
    }

    fn draw_icon(&self, origin: Point, icon: IconRef) {
        // Drawn from lines and rectangles: an app carries no icon assets.
        xpui_chrome::draw_icon(self, origin, icon);
    }

    fn icon_size(&self, icon: IconRef) -> i32 {
        xpui_chrome::icon_size(icon)
    }

    fn fill_shape(&self, rect: Rect, shape: Shape, ink: Ink) {
        let (area, radius) = rounded(rect, shape);
        let (origin, size) = (area.origin, area.size);
        if radius == 0 {
            return fill(area, paint(ink));
        }
        dsn_fill_round(
            origin.x,
            origin.y,
            size.width,
            size.height,
            paint(ink),
            radius,
            DSN_CORNERS_ALL,
        );
    }

    // Strokes, thick lines and triangles are left to the framework's own
    // drawing, in rows of fill_rect and draw_line, as on every backend: the
    // firmware would draw them in solid ink whatever the paint, an even line
    // one pixel wider, and a rounded stroke's hole with the outer radius.

    fn draw_text_ink(&self, origin: Point, text: &str, font: FontId, style: FontStyle, ink: Ink) {
        // Dessen draws text in ink or inverted; a grey label is drawn in ink.
        let inverted = if ink == Ink::White {
            DSN_TEXT_INVERTED
        } else {
            0
        };
        self::text(origin, text, font, text_flags(style) | inverted);
    }

    // A popup shown before `update` blocks: on the panel now, not after the
    // frame, when `run` refreshes, with the frame settling owed it.
    fn refresh(&self) {
        crate::refresh_panel();
    }
}

impl TextMetrics for Backend {
    fn font(&self, role: FontRole) -> FontId {
        let font = match role {
            FontRole::UiSmall => DSN_FONT_SMALL,
            FontRole::Ui | FontRole::Reader => DSN_FONT_BODY,
            FontRole::Title => DSN_FONT_TITLE,
        };
        FontId(font + 1)
    }

    #[inline(never)]
    fn text_width(&self, font: FontId, text: &str, style: FontStyle) -> i32 {
        // Measured by the firmware's own renderer, the one that paints it.
        let packed = dsn_measure_text(text.as_bytes(), dessen_font(font), text_flags(style));
        (packed >> 16) as i32
    }

    fn line_height(&self, font: FontId) -> i32 {
        dsn_line_height(dessen_font(font))
    }
}
