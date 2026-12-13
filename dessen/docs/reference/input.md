# Input frames

The `input` module: how one finished dessen event becomes the frames `xpui`
polls, and the clock those frames read.

[`run`](backend.md#xpui_dessenrun) feeds these frames; an app never needs to.
They are public so the mapping can be read and tested on its own.

## Topics

| | |
|---|---|
| [`Frame`](#xpui_desseninputframe) | One frame of input, as `InputSource` answers it. |
| [`frames`](#xpui_desseninputframes) | The frames one dessen event becomes, and how many of the four are used. |

## `xpui_dessen::input::Frame`

One frame of input, as `InputSource` answers it.

```text
pub struct Frame
```

### Fields

#### `xpui_dessen::input::Frame::button`

The button pressed and released this frame.

#### `xpui_dessen::input::Frame::tap`

A completed tap.

#### `xpui_dessen::input::Frame::held`

A finger resting here.

#### `xpui_dessen::input::Frame::released`

The finger lifted this frame.

#### `xpui_dessen::input::Frame::swipe`

A swipe this frame.

#### `xpui_dessen::input::Frame::long_pressed`

The button was held past the firmware's long press: a Confirm marked
`DSN_EV_HELD`.

The backend's `InputSource::long_pressed` answers it, and xpui
then sends the focused control's `.on_long_press` message. The firmware decides
the threshold; nothing here times a key.

## `xpui_dessen::input::frames`

The frames one dessen event becomes, and how many of the four are used.

```text
pub fn frames(event: u32) -> ([Frame; 4], usize)
```

An event this backend does not know becomes no frames.

**Example — a long press is three held frames and a lift**

```rust
use xpui::Point;
use xpui_dessen::input::frames;

let event = dessen::DSN_EV_LONG_PRESS as u32 | 30 << 8 | 40 << 20;
let (frames, len) = frames(event);
assert_eq!(len, 4);
assert!(frames[..3].iter().all(|frame| frame.held == Some(Point::new(30, 40))));
assert!(frames[3].released && frames[3].tap == Some(Point::new(30, 40)));
```
