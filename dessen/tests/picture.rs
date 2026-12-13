//! A picture from the card drawn by the board while a canvas draws, through
//! the doubles: the call it makes, and what it answers.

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
    hint_height: 0,
};

/// What `library::draw_image` answered and asked of the board when a
/// canvas `size` big, drawn at 5, 6 on a board answering `board`, drew the
/// picture at `path` into `area`, which is relative to the canvas.
fn drawn(board: Board, size: Size, path: &'static [u8], area: Rect) -> (bool, Vec<Op>) {
    testing::reset(PORTRAIT);
    xpui_dessen::install();
    testing::board(board);
    let answer = Rc::new(Cell::new(None));
    let answered = Rc::clone(&answer);
    let canvas = Canvas::new(move |pen: &Pen, bounds: Rect| {
        let area = Rect::new(
            bounds.x() + area.x(),
            bounds.y() + area.y(),
            area.width(),
            area.height(),
        );
        answered.set(Some(library::draw_image(pen, path, area)));
    })
    .sized(move |_| size);
    let mut node = xpui::testing::lower::<()>(canvas);
    node.measure(Size::new(480, 800));
    testing::take_ops();
    node.render(Point::new(5, 6));
    let ops = testing::take_ops();
    (answer.get().expect("the canvas drew"), ops)
}

#[test]
fn a_picture_is_drawn_by_the_board_centred_in_its_box_inside_the_canvas_clip() {
    let _guard = testing::lock();
    let board = Board {
        image: Some((30, 45)),
        ..Board::default()
    };
    let (answer, ops) = drawn(
        board,
        Size::new(40, 60),
        b"/covers/a.jpg",
        Rect::new(0, 0, 40, 60),
    );
    assert!(answer, "the board drew it");
    // Flags 1: dessen's DSN_IMAGE_CENTER, without DSN_IMAGE_TRANSPARENT (2),
    // so its white is painted white.
    let picture = Op::Image("/covers/a.jpg".into(), 5, 6, 40, 60, 1);
    let at = ops
        .iter()
        .position(|op| *op == picture)
        .expect("drawn by the board");
    // The canvas's clip is set before, so the board cuts the picture to it.
    assert!(
        ops[..at].contains(&Op::Clip(5, 6, 40, 60)),
        "clipped to the canvas: {ops:?}"
    );
    // No bits pass through the app: the board draws the file itself.
    assert!(!ops.iter().any(|op| matches!(op, Op::Bitmap(..))));
}

#[test]
fn a_picture_the_board_cannot_draw_answers_false() {
    let _guard = testing::lock();
    // No such file: the board is asked, and says so.
    let (answer, ops) = drawn(
        Board::default(),
        Size::new(40, 60),
        b"/none.jpg",
        Rect::new(0, 0, 40, 60),
    );
    assert!(!answer, "no file, no picture");
    assert!(ops.iter().any(|op| matches!(op, Op::Image(..))));

    // An empty box, or one past what the board decodes: not asked at all.
    let board = || Board {
        image: Some((30, 45)),
        ..Board::default()
    };
    for area in [
        Rect::new(0, 0, 0, 60),
        Rect::new(0, 0, 40, -1),
        Rect::new(0, 0, 40, 4096),
    ] {
        let (answer, ops) = drawn(board(), Size::new(40, 60), b"/covers/a.jpg", area);
        assert!(!answer, "{area:?} is refused");
        assert!(
            !ops.iter().any(|op| matches!(op, Op::Image(..))),
            "{area:?}"
        );
    }
}
