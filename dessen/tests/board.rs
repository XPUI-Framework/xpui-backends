//! What the board knows beyond its screen, through the doubles: the shelf,
//! covers, the clock and battery, and a splash shown while the app builds.

use xpui::testing::Node;
use xpui::{App, ClockFormat, Point, Screen, Size, Text, View};
use xpui_dessen::testing::{self, Board, Op};
use xpui_dessen::{Device, library, status};

const PORTRAIT: Device = Device {
    width: 480,
    height: 800,
    has_touch: true,
    has_buttons: true,
    has_psram: false,
    hint_height: 0,
};

fn on(board: Board) {
    testing::reset(PORTRAIT);
    xpui_dessen::install();
    testing::board(board);
}

#[test]
fn the_shelf_reads_books_and_skips_records_without_a_path() {
    let _guard = testing::lock();
    on(Board {
        shelf: "/a.epub\tDune\tHerbert\nnot a path\tX\n/b.epub\tEmma\n".into(),
        progress: 42,
        ..Board::default()
    });
    let books = library::shelf(0, 4).expect("two books");
    let titles: Vec<_> = books
        .iter()
        .map(|book| (book.title.as_str(), book.author.as_str()))
        .collect();
    assert_eq!(titles, [("Dune", "Herbert"), ("Emma", "")]);
    assert_eq!(books[0].percent, Some(42));
    // Past the end there is nothing; a progress over 100 is unknown.
    assert!(library::shelf(3, 4).is_none());
    on(Board {
        shelf: "/a.epub\tDune\n".into(),
        progress: 140,
        ..Board::default()
    });
    assert_eq!(library::shelf(0, 1).unwrap()[0].percent, None);
    on(Board::default());
    assert!(library::shelf(0, 4).is_none(), "no books, no shelf");
}

#[test]
fn a_cover_is_cut_to_its_rows_and_drawn_as_the_board_sent_it() {
    let _guard = testing::lock();
    // 6 x 8, narrower than 3:4: a byte a row, eight after the header.
    let bits = [0x80, 0x40, 0x20, 0x10, 0x08, 0x04, 0x00, 0xfc];
    let mut cover = vec![6, 0, 8, 0];
    cover.extend_from_slice(&bits);
    on(Board {
        cover,
        ..Board::default()
    });
    let cover = library::cover("/a.epub", 8, 4096).expect("a cover");
    let mut image = xpui::testing::lower::<()>(cover);
    image.measure(Size::new(480, 800));
    assert_eq!(image.size(), Size::new(6, 8));
    testing::take_ops();
    image.render(Point::new(5, 6));
    let drawn = testing::take_ops().into_iter().find_map(|op| match op {
        Op::Bitmap(x, y, width, height, bytes, ..) => Some((x, y, width, height, bytes)),
        _ => None,
    });
    let (x, y, width, height, bytes) = drawn.expect("drawn as a bitmap");
    assert_eq!((x, y, width, height), (5, 6, 6, 8));
    assert_eq!(bytes.len(), 8, "cut to its rows");
    // dessen's set bit is ink, xpui's clear bit, and the mask format is xpui's.
    assert_eq!(
        bytes,
        bits.map(|byte| !byte),
        "the board's pixels, in xpui's polarity"
    );

    // Shorter than its header says, or none at all: no cover.
    on(Board {
        cover: vec![6, 0, 8, 0, 0x80],
        ..Board::default()
    });
    assert!(library::cover("/a.epub", 8, 4096).is_none());
    on(Board::default());
    assert!(library::cover("/a.epub", 8, 4096).is_none());

    // A size of nothing, or wider than 3:4, which the buffer has no room
    // for: no cover either, rather than a picture cut short.
    on(Board {
        cover: vec![0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        ..Board::default()
    });
    assert!(library::cover("/a.epub", 8, 4096).is_none());
    let mut wide = vec![16, 0, 8, 0];
    wide.extend_from_slice(&[0; 16]);
    on(Board {
        cover: wide,
        ..Board::default()
    });
    assert!(library::cover("/a.epub", 8, 4096).is_none());
}

#[test]
fn the_status_line_says_what_the_board_knows() {
    let _guard = testing::lock();
    on(Board {
        clock: Some((13, 5)),
        // The power state sits above the percent.
        battery: 0x0100 | 87,
        ..Board::default()
    });
    assert_eq!(status::clock(), Some((13, 5)));
    assert_eq!(status::battery(), Some(87));
    assert_eq!(
        status::status(ClockFormat::TwelveHour)
            .middle("p. 4")
            .text(),
        "1:05 PM  p. 4  87%"
    );
    assert_eq!(
        status::status(ClockFormat::TwentyFourHour).text(),
        "13:05  87%",
        "the reader's choice, passed through"
    );
    on(Board::default());
    assert_eq!(status::status(ClockFormat::TwelveHour).text(), "");
}

#[test]
fn run_paints_a_splash_then_the_screen_it_built() {
    struct Puzzle;
    impl Screen for Puzzle {
        type Message = ();
        fn body(&self) -> impl View<()> {
            Text::new("Puzzle")
        }
        fn update(&mut self, _: ()) {}
    }
    let _guard = testing::lock();
    on(Board::default());
    let backend = xpui_dessen::install();
    xpui_dessen::run(
        backend,
        App::splash(xpui::LoadingView::new("Making a puzzle"), || Puzzle),
    );
    let ops = testing::take_ops();
    let at = |label: &str| {
        ops.iter()
            .position(|op| matches!(op, Op::Text(_, _, s, _, _) if s == label))
            .unwrap_or_else(|| panic!("{label} was not drawn: {ops:?}"))
    };
    let refreshes: Vec<_> = ops
        .iter()
        .enumerate()
        .filter(|(_, op)| **op == Op::Refresh)
        .map(|(index, _)| index)
        .collect();
    assert!(
        at("Making a puzzle") < refreshes[0],
        "the splash reaches the panel first"
    );
    assert!(
        refreshes[0] < at("Puzzle") && at("Puzzle") < refreshes[1],
        "then the screen"
    );
}
