//! A picture from the card, a 1-bit BMP as dessen's `image_convert` makes
//! it, drawn while a canvas draws, through the doubles: where it goes, and
//! what it answers.

use std::cell::Cell;
use std::rc::Rc;

use xpui::testing::Node;
use xpui::{Canvas, Pen, Point, Rect, Size};
use xpui_dessen::testing::{self, Board, Op};
use xpui_dessen::{Device, library};

const PORTRAIT: Device = Device {
    width: 480,
    height: 800,
    has_touch: true,
    has_buttons: true,
    has_psram: false,
    hint_height: 0,
};

/// What `library::draw_image` answered and drew when a canvas 40 x 60, at
/// 5, 6, drew the picture at `path` into its bounds, the board's picture
/// `image` wide and tall.
fn drawn(image: Option<(i32, i32)>, path: &'static [u8]) -> (bool, Vec<Op>) {
    testing::reset(PORTRAIT);
    xpui_dessen::install();
    testing::board(Board {
        image,
        ..Board::default()
    });
    let answer = Rc::new(Cell::new(None));
    let answered = Rc::clone(&answer);
    let canvas = Canvas::new(move |pen: &Pen, bounds: Rect| {
        answered.set(Some(library::draw_image(pen, path, bounds)));
    })
    .sized(|_| Size::new(40, 60));
    let mut node = xpui::testing::lower::<()>(canvas);
    node.measure(Size::new(480, 800));
    testing::take_ops();
    node.render(Point::new(5, 6));
    let ops = testing::take_ops();
    (answer.get().expect("the canvas drew"), ops)
}

#[test]
fn a_picture_is_drawn_at_its_size_centred_in_its_box_inside_the_canvas_clip() {
    let _guard = testing::lock();
    // As tall as the box and wider, as a cover converted at its height is:
    // its middle shows, the canvas's clip cutting its sides.
    let (answer, ops) = drawn(Some((50, 60)), b"/app/cache-cover.bmp");
    assert!(answer, "drawn");
    let picture = Op::Image("/app/cache-cover.bmp".into(), 5 + (40 - 50) / 2, 6);
    let at = ops
        .iter()
        .position(|op| *op == picture)
        .expect("drawn from the card");
    assert!(
        ops[..at].contains(&Op::Clip(5, 6, 40, 60)),
        "clipped to the canvas: {ops:?}"
    );
    // A smaller one sits in the middle of the box.
    let (answer, ops) = drawn(Some((20, 30)), b"/a.bmp");
    assert!(answer);
    assert!(ops.contains(&Op::Image("/a.bmp".into(), 5 + 10, 6 + 15)));
}

#[test]
fn a_picture_that_cannot_be_drawn_answers_false() {
    let _guard = testing::lock();
    // No such file: nothing is asked of the drawing.
    let (answer, ops) = drawn(None, b"/none.bmp");
    assert!(!answer, "no file, no picture");
    assert!(!ops.iter().any(|op| matches!(op, Op::Image(..))));
    // A header no BMP has (no width), or one wider than the drawing takes:
    // refused from the header, before any arithmetic or drawing.
    for image in [(0, 60), (4097, 60), (i32::MIN, 60), (20, 32768)] {
        let (answer, ops) = drawn(Some(image), b"/a.bmp");
        assert!(!answer, "{image:?} is refused");
        assert!(
            !ops.iter().any(|op| matches!(op, Op::Image(..))),
            "{image:?}"
        );
    }
}
