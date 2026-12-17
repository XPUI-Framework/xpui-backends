//! The dessen calls this backend makes, from one place.
//!
//! On the VM they are `dessen`'s own: one `ecall` each, sanitized by the
//! firmware on the far side. Everywhere else there is no VM to call, so the
//! same names come from [`crate::testing`], which records each call and answers
//! measurements from fixed metrics. Nothing above this module knows which.

#[cfg(all(target_arch = "riscv32", feature = "inspect"))]
pub(crate) use dessen::dsn_describe;
#[cfg(target_arch = "riscv32")]
pub(crate) use dessen::image::draw as image_draw;
#[cfg(target_arch = "riscv32")]
pub(crate) use dessen::{
    dsn_back_button, dsn_battery, dsn_bitmap, dsn_book_cover, dsn_book_progress, dsn_button_hints,
    dsn_clear, dsn_clock, dsn_device, dsn_fill, dsn_fill_round, dsn_fs_read_at, dsn_line,
    dsn_line_height, dsn_measure_text, dsn_recent_shelf, dsn_recents, dsn_refresh, dsn_screen,
    dsn_set_clip, dsn_stroke, dsn_text_box, dsn_wait_event,
};

#[cfg(all(not(target_arch = "riscv32"), feature = "inspect"))]
pub(crate) use crate::testing::calls::dsn_describe;
#[cfg(not(target_arch = "riscv32"))]
pub(crate) use crate::testing::calls::{
    dsn_back_button, dsn_battery, dsn_bitmap, dsn_book_cover, dsn_book_progress, dsn_button_hints,
    dsn_clear, dsn_clock, dsn_device, dsn_fill, dsn_fill_round, dsn_fs_read_at, dsn_line,
    dsn_line_height, dsn_measure_text, dsn_recent_shelf, dsn_recents, dsn_refresh, dsn_screen,
    dsn_set_clip, dsn_stroke, dsn_text_box, dsn_wait_event, image_draw,
};
