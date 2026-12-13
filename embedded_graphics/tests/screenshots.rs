//! End-to-end: a screen, through the framework, through this backend, onto
//! pixels.
//!
//! Everything else tests one layer. This tests all of them at once, which is
//! the only way to catch the failures that live between layers — a component
//! measured with one font and painted with another, chrome drawn under content
//! instead of over it, a clip that never gets lifted.
//!
//! Each case compares the whole panel against a committed PNG in
//! `tests/screenshots/`, pixel for pixel. The numeric assertions beside them
//! pin the things a picture cannot argue about on its own.
//!
//! ```bash
//! UPDATE_SNAPSHOTS=1 cargo test -p xpui-embedded-graphics
//! open embedded_graphics/tests/screenshots/
//! ```

use std::sync::{Mutex, MutexGuard};

use xpui::screen::Screen;
use xpui::{
    App, BarButton, Hint, Ink, Key, List, ListRow, Modal, NavigationScreen, Pen, Point,
    ProgressView, Reading, Rect, Scrim, ScrollView, Section, Slider, Stepper, Text, Toggle, View,
    hstack, vstack,
};
use xpui_eg::{Backend, Palette};
use xpui_screenshot::Framebuffer as TestDisplay;
use xpui_screenshot::assert_screenshot;

/// A portrait e-reader panel.
const WIDTH: i32 = 480;
const HEIGHT: i32 = 800;

/// The installed host is process-wide, so only one of these runs at a time.
static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    SERIAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Installs a fresh backend over a fresh panel.
fn install() -> &'static Backend<TestDisplay> {
    let backend = Backend::leak(TestDisplay::new(WIDTH, HEIGHT), Palette::INK_IS_ON);
    // Safety: serialised by `SERIAL`, and nothing has rendered on this backend.
    unsafe { xpui::host::install(backend) };
    backend
}

/// Renders `screen` and compares the panel against `name`'s golden.
fn shoot<S: Screen + 'static>(name: &str, screen: S) -> &'static Backend<TestDisplay> {
    let backend = install();
    let mut app = App::new(screen);
    app.render();
    capture(backend, name);
    backend
}

fn capture(backend: &'static Backend<TestDisplay>, name: &str) {
    backend.with_display(|display| assert_screenshot(name, display));
}

// -- screens ---------------------------------------------------------------

/// A screen pushed over another, with a toolbar and a hint.
struct Shelf;

impl Screen for Shelf {
    type Message = ();

    fn body(&self) -> impl View<Self::Message> {
        NavigationScreen::new(Text::new("Middlemarch"))
            .title("Shelf 3")
            .toolbar([BarButton::new(plus, "New Shelf", ()), BarButton::help(())])
            .hint("Tap a book to move it.")
    }

    fn update(&mut self, _message: ()) {}
}

/// A plus a third of the glyph's width each way from its middle: this crate
/// has no icon set of its own to take one from.
fn plus(pen: &Pen, bounds: Rect) {
    let middle = Point::new(
        bounds.x() + bounds.width() / 2,
        bounds.y() + bounds.height() / 2,
    );
    let reach = bounds.width() / 3;
    pen.line(
        Point::new(middle.x - reach, middle.y),
        Point::new(middle.x + reach, middle.y),
        1,
        Ink::Black,
    );
    pen.line(
        Point::new(middle.x, middle.y - reach),
        Point::new(middle.x, middle.y + reach),
        1,
        Ink::Black,
    );
}

struct Settings {
    hyphenation: bool,
}

impl Screen for Settings {
    type Message = ();

    fn body(&self) -> impl View<Self::Message> {
        NavigationScreen::new(vstack![12;
            List::new()
                .push(ListRow::new("Wi-Fi").value("Off").on_tap(()))
                .push(ListRow::new("Storage").subtitle("3.1 GB free").on_tap(()))
                .push(ListRow::new("Language").value("English").on_tap(())),
            Toggle::new("Hyphenation", self.hyphenation, "On", "Off").on_change(|_| ()),
            ProgressView::percent(62).label(""),
        ])
        .title("Settings")
    }

    fn update(&mut self, _message: Self::Message) {}

    fn title(&self) -> Option<&'static str> {
        Some("Settings")
    }
}

struct Light {
    level: i32,
}

impl Screen for Light {
    type Message = i32;

    fn body(&self) -> impl View<Self::Message> {
        NavigationScreen::new(vstack![16;
            hstack![8; Text::new("Brightness").bold(), Text::new("60%")],
            Stepper::new(self.level).on_change(|v| v),
            Slider::new(Reading { value: self.level, max: 100 }).on_change(|v| v),
        ])
        .title("Light")
        .button_hints(Hint::Standard, Hint::text("Save"), Hint::None, Hint::None)
    }

    fn update(&mut self, message: Self::Message) {
        self.level = message.clamp(0, 100);
    }

    fn title(&self) -> Option<&'static str> {
        Some("Light")
    }
}

struct Picker {
    open: bool,
}

impl Screen for Picker {
    type Message = usize;

    fn body(&self) -> impl View<Self::Message> {
        NavigationScreen::new(
            List::new()
                .push(ListRow::new("Font").value("Serif").on_tap(0))
                .push(ListRow::new("Size").value("16").on_tap(1)),
        )
        .title("Reading")
        .cover_if(
            self.open,
            Modal::picker("Font", ["Serif", "Sans", "Mono"])
                .selected(1)
                .on_select(|i| i)
                .scrim(Scrim::Dim),
        )
    }

    fn update(&mut self, _message: Self::Message) {}

    fn title(&self) -> Option<&'static str> {
        Some("Reading")
    }
}

struct LongPage;

impl Screen for LongPage {
    type Message = usize;

    fn body(&self) -> impl View<Self::Message> {
        NavigationScreen::new(ScrollView::new(vstack![10;
            Section::new("Display", List::new()
                .push(ListRow::new("Brightness").value("60%").on_tap(0))
                .push(ListRow::new("Warmth").value("30%").on_tap(1))
                .push(ListRow::new("Invert").value("Off").on_tap(2))),
            Section::new("Reading", List::new()
                .push(ListRow::new("Font").value("Serif").on_tap(3))
                .push(ListRow::new("Margins").value("Medium").on_tap(4))
                .push(ListRow::new("Spacing").value("1.4").on_tap(5))),
            Section::new("System", List::new()
                .push(ListRow::new("Language").value("English").on_tap(6))
                .push(ListRow::new("Sleep").value("15 min").on_tap(7))
                .push(ListRow::new("Storage").value("3.1 GB").on_tap(8))),
            Section::new("About", List::new()
                .push(ListRow::new("Firmware").value("1.4.2").on_tap(9))
                .push(ListRow::new("Serial").value("X4-0001").on_tap(10))
                .push(ListRow::new("Licences").on_tap(11))),
            // Past the bottom of the panel on purpose. A page that fits never
            // scrolls, and every assertion below would pass without the thing
            // they are named after ever happening.
            Section::new("Network", List::new()
                .push(ListRow::new("Wi-Fi").value("Off").on_tap(12))
                .push(ListRow::new("Sync").value("Never").on_tap(13))
                .push(ListRow::new("Proxy").value("None").on_tap(14))),
        ]))
        .title("All settings")
    }

    fn update(&mut self, _message: Self::Message) {}

    fn title(&self) -> Option<&'static str> {
        Some("All settings")
    }
}

// -- the shots -------------------------------------------------------------

#[test]
fn settings_screen() {
    let _guard = serial();
    let backend = shoot("settings", Settings { hyphenation: true });

    // The golden proves the frame is the one that was blessed; these say what
    // makes it the right frame, so a reviewer blessing a change can tell.
    // "Some ink somewhere" would be true of any frame at all, so each one
    // names a band and what belongs in it.
    let header = backend.with_display(|d| d.ink_in(0, 0, WIDTH, 56));
    let hints = backend.with_display(|d| d.ink_in(0, HEIGHT - 40, WIDTH, 40));
    let between = backend.with_display(|d| d.ink_in(0, 56, WIDTH, HEIGHT - 96));

    assert!(header > 0, "the header band has a title in it");
    assert!(hints > 0, "the hint band has its four labels");
    assert!(between > header, "and the content is the bulk of the frame");

    // A root screen's bar is its title alone: no rule under it.
    let rule = backend.with_display(|d| d.ink_in(0, 48, WIDTH, 1));
    assert_eq!(rule, 0, "a root bar is not ruled");
}

/// A pushed screen: the way back, its title and a rule, two toolbar glyphs,
/// and a hint over the content's bottom.
#[test]
fn pushed_screen() {
    let _guard = serial();
    let backend = install();
    let mut app = App::new(Settings { hyphenation: true });
    app.push(Shelf);
    app.render();
    capture(backend, "pushed");

    // The 40-px bar ends at 48; a toolbar button's focus mark reaches 7 px
    // past it, and the rule sits 2 px clear of that.
    let rule = backend.with_display(|d| d.ink_in(0, 57, WIDTH, 1));
    assert_eq!(rule, WIDTH as usize, "the rule spans the panel");
    let above = backend.with_display(|d| d.ink_in(0, 55, WIDTH, 2));
    let below = backend.with_display(|d| d.ink_in(0, 58, WIDTH, 2));
    assert_eq!((above, below), (0, 0), "nothing touches the rule");
}

#[test]
fn brightness_screen() {
    let _guard = serial();
    shoot("brightness", Light { level: 60 });
}

#[test]
fn reading_screen_without_a_dialog() {
    let _guard = serial();
    shoot("picker_closed", Picker { open: false });
}

/// The dialog dims what is behind it rather than hiding it, so the list must
/// still be partly visible under the scrim.
#[test]
fn reading_screen_with_a_dialog() {
    let _guard = serial();
    let backend = shoot("picker_open", Picker { open: true });

    // Counting ink over the whole panel proves almost nothing: the scrim alone
    // inks one parity, so "more than a quarter" is satisfied by a dialog that
    // never cleared its background at all. The assertion that bites compares
    // *inside* the dialog against the scrim around it.
    let scrim = backend.with_display(|d| d.ink_in(0, 60, WIDTH, 200));
    let dialog = backend.with_display(|d| d.ink_in(120, 330, 240, 120));

    let scrim_density = scrim as f32 / (WIDTH * 200) as f32;
    let dialog_density = dialog as f32 / (240 * 120) as f32;

    assert!(
        scrim_density > 0.4,
        "the scrim darkened what is behind the dialog ({scrim_density:.2})"
    );
    assert!(
        dialog_density < scrim_density / 2.0,
        "and the dialog cleared its own background out of it \
         (dialog {dialog_density:.2} vs scrim {scrim_density:.2})"
    );
}

#[test]
fn a_long_page_scrolled_to_the_top() {
    let _guard = serial();
    let backend = shoot("scrolling_top", LongPage);

    // The indicator is drawn only when the content overflows, so its presence
    // is the proof that this page is long enough to be worth the name.
    let right_edge = backend.with_display(|d| d.ink_in(WIDTH - 8, 60, 8, 700));
    assert!(
        right_edge > 0,
        "a scroll indicator must be visible, or this page fits and nothing here scrolls"
    );
}

/// Walking focus to the bottom scrolls the page. The screenshot is the proof
/// that content moved and the chrome did not.
#[test]
fn a_long_page_scrolled_to_the_bottom() {
    let _guard = serial();
    let backend = install();
    let mut app = App::new(LongPage);
    app.render();

    // Wrap backwards to the last control.
    backend.begin_frame(0);
    backend.press(Key::Up);
    app.tick();
    app.render();

    capture(backend, "scrolling_bottom");

    // The hint band is drawn after the clip is lifted. If the lift were
    // missed, the scrolling content's clip would swallow it.
    assert!(
        backend.with_display(|d| d.ink_in(0, HEIGHT - 40, WIDTH, 40)) > 0,
        "the button hints survived the scroll view's clip"
    );

    // Nothing but the rule under the bar may paint above the content band:
    // the clip is what keeps the scrolled-up content off the header, and a
    // scroll view that leaked would show its overflow right here.
    let above = backend.with_display(|d| d.ink_in(0, 50, WIDTH, 9));
    assert_eq!(
        above,
        usize::try_from(WIDTH).unwrap(),
        "only the rule; content scrolled up under the header must be clipped away"
    );
}

/// Two books over a footer of three tabs, the first showing. What it was
/// sent, in `sent`.
#[derive(Default)]
struct Tabbed {
    sent: std::rc::Rc<std::cell::RefCell<Vec<usize>>>,
}

/// A tab's icon: a solid square.
static TAB_ICON: [u8; 3 * 24] = [0x00; 3 * 24];

impl Screen for Tabbed {
    type Message = usize;

    fn body(&self) -> impl View<Self::Message> {
        let books = List::new()
            .push(ListRow::new("Middlemarch").on_tap(0))
            .push(ListRow::new("Persuasion").on_tap(1));
        let tabs = ["Home", "Files", "Settings"]
            .map(|title| xpui::Label::image(xpui::Image::new(&TAB_ICON, 24, 24), title));
        let bar = xpui::TabBar::new(tabs, Some(0)).on_select(|index| 10 + index);
        NavigationScreen::new(books).title("Shelf").footer(bar)
    }

    fn update(&mut self, message: Self::Message) {
        self.sent.borrow_mut().push(message);
    }
}

/// The keys walk off the last book into the tab bar: Down three times puts
/// focus on the second tab, highlighted, while the first stays marked as
/// showing.
#[test]
fn a_tab_bar_walked_by_the_keys() {
    let _guard = serial();
    let backend = install();
    let mut app = App::new(Tabbed::default());
    app.render();

    for frame in 1..=3 {
        backend.begin_frame(frame);
        backend.press(Key::Down);
        app.tick();
        app.render();
    }

    capture(backend, "tab_bar_focused");
}

/// The tab bar as the foot of a panel with no keys, so no hint band under it:
/// two Downs highlight the showing tab. The highlight keeps 2 px clear of
/// the tab's mark and stays inside the bar, off the panel's edge.
#[test]
fn a_tab_bar_at_the_panels_foot_highlights_its_showing_tab() {
    let _guard = serial();
    let metrics = xpui_chrome::Metrics::DEFAULT.without_button_hints();
    let backend = Backend::new(TestDisplay::new(WIDTH, HEIGHT), Palette::INK_IS_ON)
        .with_metrics(metrics)
        .leaked();
    // Safety: serialised by `SERIAL`, and nothing has rendered on this backend.
    unsafe { xpui::host::install(backend) };
    let mut app = App::new(Tabbed::default());
    app.render();

    for frame in 1..=2 {
        backend.begin_frame(frame);
        backend.press(Key::Down);
        app.tick();
        app.render();
    }

    capture(backend, "tab_bar_footer_focused");
    // The room under the content stays clear: the highlight stays inside
    // the bar.
    assert_eq!(
        backend.with_display(|display| display.ink_in(0, HEIGHT - 9, WIDTH, 9)),
        0,
        "the highlight reached the panel's edge"
    );
}

/// Somewhere on the middle tab, "Files", in the bar above the hint band.
const FILES: Point = Point::new(WIDTH / 2, 720);

/// With keys and a touchscreen, an X4 Pro, a tap on a tab selects it,
/// painted as three Downs paint it, then sends it in the frame after; the
/// keys go on from there.
#[test]
fn a_tap_on_a_tab_highlights_it_on_a_board_with_keys_and_touch() {
    let _guard = serial();
    let backend = Backend::new(TestDisplay::new(WIDTH, HEIGHT), Palette::INK_IS_ON)
        .with_touchscreen(true)
        .leaked();
    // Safety: serialised by `SERIAL`, and nothing has rendered on this backend.
    unsafe { xpui::host::install(backend) };
    let screen = Tabbed::default();
    let sent = screen.sent.clone();
    let mut app = App::new(screen);
    app.render();

    backend.begin_frame(1);
    backend.tap(FILES);
    app.tick();
    app.render();
    assert!(sent.borrow().is_empty(), "the selection is painted first");
    capture(backend, "tab_bar_focused");

    backend.begin_frame(2);
    app.tick();
    app.render();
    assert_eq!(*sent.borrow(), [11], "then the tap sends the middle tab");

    backend.begin_frame(3);
    backend.press(Key::Confirm);
    app.tick();
    app.render();
    assert_eq!(
        *sent.borrow(),
        [11, 11],
        "Confirm, from where the finger was"
    );
}

/// On a touch-only board nothing is highlighted until a tap: then the tap selects
/// the tab, painted as with keys, and sends it in the frame after.
#[test]
fn a_tap_on_a_tab_highlights_it_on_a_touch_only_board() {
    let _guard = serial();
    let backend = Backend::new(TestDisplay::new(WIDTH, HEIGHT), Palette::INK_IS_ON)
        .touch_only()
        .leaked();
    // Safety: serialised by `SERIAL`, and nothing has rendered on this backend.
    unsafe { xpui::host::install(backend) };
    let screen = Tabbed::default();
    let sent = screen.sent.clone();
    let mut app = App::new(screen);
    app.render();
    let before = backend.with_display(|display| display.ink().to_vec());

    backend.begin_frame(1);
    backend.tap(FILES);
    app.tick();
    app.render();
    assert!(sent.borrow().is_empty(), "the selection is painted first");
    let after = backend.with_display(|display| display.ink().to_vec());
    assert!(before != after, "no highlight before the tap; one after it");
    capture(backend, "tab_bar_focused");

    backend.begin_frame(2);
    app.tick();
    app.render();
    assert_eq!(*sent.borrow(), [11], "then the tap sends the middle tab");
}
