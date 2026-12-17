# The board's data

What a dessen board knows beyond its screen, for an app to show: the
recents shelf, book covers and pictures from the card in `library`, and the
clock and battery in `status`. Each is a plain function an app calls when it builds a screen, so an
app that shows none of it links none of it. The answers are values and `xpui`
views (an [`Image`](https://docs.rs/xpui), a `StatusText`); drawing them is
`xpui`'s job, but for a picture on the card, drawn from a canvas a strip at a
time with `draw_image`.

## Topics

| | |
|---|---|
| [`shelf`](#xpui_dessenlibraryshelf) | The books `start..start + count` of the shelf (recently opened, then recently added), or `None` when there are none there. Firmware without the shelf answers its recents instead, for the first page. |
| [`Book`](#xpui_dessenlibrarybook) | One book on the shelf. |
| [`cover`](#xpui_dessenlibrarycover) | The cover of the book at `path`, `height` pixels tall, in a buffer of at most `max` bytes; `None` when it has none or the board cannot decode one. |
| [`draw_image`](#xpui_dessenlibrarydraw_image) | Draws the 1-bit BMP at `path` on the card, as [`system::dsn_image_convert`](crate::system) makes one of a JPEG or a PNG, centred in `area`, while a [`Canvas`](xpui::Canvas) draws. |
| [`status`](#xpui_dessenstatusstatus) | A status line with whichever of the time and the charge the board has. |
| [`clock`](#xpui_dessenstatusclock) | The time on the board's clock, as hour (0 to 23) and minute; `None` when it has none, or it was never set. |
| [`battery`](#xpui_dessenstatusbattery) | The battery's charge in percent; `None` when the board does not say. |

## `xpui_dessen::library::shelf`

The books `start..start + count` of the shelf (recently opened, then recently added), or `None` when there are none there. Firmware without the shelf answers its recents instead, for the first page.

```text
pub fn shelf(start: u32, count: usize) -> Option<Vec<Book>>
```

## `xpui_dessen::library::Book`

One book on the shelf.

```text
pub struct Book
```

### Fields

#### `xpui_dessen::library::Book::path`

Where it is on the SD card, to open it.

#### `xpui_dessen::library::Book::title`

Its title.

#### `xpui_dessen::library::Book::author`

Its author; empty when unknown.

#### `xpui_dessen::library::Book::percent`

How much of it is read, 0 to 100; `None` when unknown.

## `xpui_dessen::library::cover`

The cover of the book at `path`, `height` pixels tall, in a buffer of at most `max` bytes; `None` when it has none or the board cannot decode one.

```text
pub fn cover(path: &str, height: i32, max: usize) -> Option<Image>
```

## `xpui_dessen::library::draw_image`

Draws the 1-bit BMP at `path` on the card, as [`system::dsn_image_convert`](crate::system) makes one of a JPEG or a PNG, centred in `area`, while a [`Canvas`](xpui::Canvas) draws.

```text
pub fn draw_image(pen: &Pen, path: &[u8], area: Rect) -> bool
```

Only a canvas's drawing has a `pen` to pass. The picture is drawn at its
own size, its white painted white, and cut to the canvas as the pen's own
drawing is: one converted at `area`'s height fills it top to bottom, and
one wider than `area` shows its middle. It is read from the card a strip
of rows at a time, through 512 bytes of stack, so the app's heap holds
none of it. `false` when there is no such file, when it is not an
uncompressed 1-bit BMP (dessen's `Error::Format`) or is wider than 4,096
pixels (`Error::TooBig`): draw something in its place.

## `xpui_dessen::status::status`

A status line with whichever of the time and the charge the board has, the time shown as `format`: the reader's choice, which the app keeps.

```text
pub fn status(format: ClockFormat) -> StatusText<'static>
```

## `xpui_dessen::status::clock`

The time on the board's clock, as hour (0 to 23) and minute; `None` when it has none, or it was never set.

```text
pub fn clock() -> Option<(u8, u8)>
```

## `xpui_dessen::status::battery`

The battery's charge in percent; `None` when the board does not say.

```text
pub fn battery() -> Option<u8>
```
