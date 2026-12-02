//! The shape half of the shim's doubles: rounded fills and inked text, each
//! recorded as it crossed.

use super::calls::{Call, record};
use super::stubs::borrow;

#[unsafe(no_mangle)]
extern "C" fn xpui_fui_fill_shape(x: i32, y: i32, w: i32, h: i32, radius: i32, ink: u8) {
    record(Call::Shape {
        x,
        y,
        w,
        h,
        radius,
        ink,
    });
}

#[unsafe(no_mangle)]
extern "C" fn xpui_fui_draw_text_ink(
    _x: i32,
    _y: i32,
    text: *const u8,
    _font_id: i32,
    style: u8,
    ink: u8,
) {
    record(Call::InkText {
        // Safety: as for `xpui_fui_draw_text`.
        text: unsafe { borrow(text) }.unwrap_or_default(),
        style,
        ink,
    });
}
