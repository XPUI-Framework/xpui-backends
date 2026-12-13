//! Painting: every primitive `xpui` asks a backend for, forwarded to the shim.

use xpui::host::{FontId, FontStyle, IconRef, Ink, Shape, Surface, raster};
use xpui::{Point, Rect, Size};

use crate::backend::Backend;
use crate::marshal::as_c;
use crate::platform::Platform;
use crate::raw;

/// The ABI's tag for an ink the shim paints itself: 0 ink, 1 paper.
fn ink_tag(ink: Ink) -> u8 {
    u8::from(ink == Ink::White)
}

/// Whether the shim's rounded fill draws this as the default canvas does:
/// ink or paper (FreeInkUI has no honest 50% paint for a curve, and light
/// grey falls back to the 50% one in rows), a radius
/// that fits its byte, and a rect well inside its 16-bit coordinates.
/// Everything else, and every stroke, wide line and triangle, the default
/// draws in rows of `fill_rect`, which the shim clips exactly: FreeInkUI's
/// own stroke keeps the outer radius for its hole, its line brush is odd
/// widths only, and its triangle loop cannot reach the 16-bit limit.
fn native(area: Rect, radius: i32, ink: Ink) -> bool {
    const FAR: i32 = 16_000;
    let inside = |v: i32| (-FAR..=FAR).contains(&v);
    !matches!(ink, Ink::Grey | Ink::LightGrey)
        && radius <= 255
        && inside(area.x())
        && inside(area.y())
        && area.width() <= FAR
        && area.height() <= FAR
}

impl<P: Platform> Surface for Backend<P> {
    fn screen_size(&self) -> Size {
        Size::new(raw::xpui_fui_screen_width(), raw::xpui_fui_screen_height())
    }

    fn clear(&self) {
        raw::xpui_fui_clear();
    }

    fn draw_text(&self, origin: Point, text: &str, font: FontId, style: FontStyle) {
        // A font this build compiled out measures zero and must draw nothing,
        // rather than painting at some arbitrary substitute size.
        if !font.is_available() {
            return;
        }
        let text = as_c(text);
        // Safety: `text` is NUL-terminated and outlives the call.
        unsafe {
            raw::xpui_fui_draw_text(
                origin.x,
                origin.y,
                text.as_ptr().cast(),
                font.0,
                style as u8,
            )
        }
    }

    fn fill_rect(&self, rect: Rect, black: bool) {
        raw::xpui_fui_fill_rect(
            rect.x(),
            rect.y(),
            rect.width(),
            rect.height(),
            u8::from(black),
        );
    }

    fn stroke_rect(&self, rect: Rect) {
        raw::xpui_fui_stroke_rect(rect.x(), rect.y(), rect.width(), rect.height());
    }

    fn draw_line(&self, from: Point, to: Point) {
        raw::xpui_fui_draw_line(from.x, from.y, to.x, to.y);
    }

    fn fill_rect_dither(&self, rect: Rect, light: bool) {
        raw::xpui_fui_fill_rect_dither(
            rect.x(),
            rect.y(),
            rect.width(),
            rect.height(),
            u8::from(light),
        );
    }

    fn scrim(&self, rect: Rect) {
        raw::xpui_fui_scrim(rect.x(), rect.y(), rect.width(), rect.height());
    }

    fn set_clip(&self, rect: Option<Rect>) {
        // A zero-sized rect is how the ABI spells "no clip", so `None` becomes
        // one rather than needing a second symbol.
        let rect = rect.unwrap_or(Rect::new(0, 0, 0, 0));
        raw::xpui_fui_set_clip(rect.x(), rect.y(), rect.width(), rect.height());
    }

    fn draw_image(&self, origin: Point, data: &[u8], size: Size) {
        if data.is_empty() || size.width <= 0 || size.height <= 0 {
            return;
        }
        // The C++ side reads `(w + 7) / 8 * h` bytes, so a short slice would
        // walk off the end of ours.
        let needed = (size.width as usize).div_ceil(8) * size.height as usize;
        if data.len() < needed {
            return;
        }
        // Safety: `data` holds at least `needed` bytes and outlives the call.
        unsafe {
            raw::xpui_fui_draw_image(data.as_ptr(), origin.x, origin.y, size.width, size.height)
        }
    }

    fn draw_icon(&self, origin: Point, icon: IconRef) {
        raw::xpui_fui_draw_icon(icon.kind, icon.variant, icon.size, origin.x, origin.y);
    }

    fn icon_size(&self, icon: IconRef) -> i32 {
        raw::xpui_fui_icon_size(icon.kind, icon.variant, icon.size)
    }

    fn fill_shape(&self, rect: Rect, shape: Shape, ink: Ink) {
        let (area, radius) = shape.fit(rect);
        if !native(area, radius, ink) {
            return raster::fill_shape(self, rect, shape, ink);
        }
        raw::xpui_fui_fill_shape(
            area.x(),
            area.y(),
            area.width(),
            area.height(),
            radius,
            ink_tag(ink),
        );
    }

    fn draw_text_ink(&self, origin: Point, text: &str, font: FontId, style: FontStyle, ink: Ink) {
        if !font.is_available() {
            return;
        }
        let text = as_c(text);
        // Safety: `text` is NUL-terminated and outlives the call.
        unsafe {
            raw::xpui_fui_draw_text_ink(
                origin.x,
                origin.y,
                text.as_ptr().cast(),
                font.0,
                style as u8,
                ink_tag(ink),
            )
        }
    }
}
