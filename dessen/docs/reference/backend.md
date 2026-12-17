# The dessen backend

The host an app installs, what it reads about the device, and the loop that
runs an app's screens.

[The README](../../README.md) runs a first app; [coverage.md](../coverage.md)
says which dessen call answers each host trait. This page is what each piece
does.

## Topics

| | |
|---|---|
| [`Backend`](#xpui_dessenbackend) | An `xpui` host over dessen's calls. |
| [`Device`](#xpui_dessendevice) | What the backend needs to know about the device, read from dessen. |
| [`main!`](#xpui_dessenmain) | Writes the app's entry point: installs the backend, builds the app with `$app`, a `fn() -> xpui::App`, and runs it until it finishes. |
| [`Installed`](#xpui_desseninstalled) | The installed backend, as `install` hands it to `run`. |
| [`install`](#xpui_desseninstall) | Builds a backend for the running device and installs it as `xpui`'s host. |
| [`run`](#xpui_dessenrun) | Runs `app` until its last screen finishes, then returns 0 for the app to exit with. |

## `xpui_dessen::Backend`

An `xpui` host over dessen's calls.

```text
pub struct Backend
```

It implements all five host traits: `Surface` and `TextMetrics` over dessen's
drawing calls, `Chrome` from xpui-chrome's painting with the button hints
left to the host (`dsn_button_hints`), and `InputSource`
and `Clock` from the frame [`run`](#xpui_dessenrun) feeds it.

**An app never holds one.** [`install`](#xpui_desseninstall) builds it for the
running device and hands back an [`Installed`](#xpui_desseninstalled) token,
which draws nothing, so an app reaches the panel only through its views. A
test builds one with [`testing::backend`](testing.md#xpui_dessentestingbackend)
or reaches the installed one with
[`testing::installed`](testing.md#xpui_dessentestinginstalled); both exist only
off `riscv32`, so code that reaches for them does not build for a device.

**Raw dessen calls are outside XPUI.** An app depends on `dessen` itself, for
`heap!` and `stack!`, so it can call `dessen::dsn_fill` or `dsn_text_box`, or
implement `xpui::host::Surface` over them. What it draws that way bypasses
layout, focus, reports and the walks; a screen draws through its views, and
art goes on a `Canvas`, with the `Pen` it is handed.

**Example — a backend for a device described by hand, in a test**

```rust
use xpui::host::InputSource;
use xpui_dessen::{Device, testing};

let touch_only = Device {
    width: 480,
    height: 800,
    has_touch: true,
    has_buttons: false,
    has_psram: false,
    hint_height: 0,
};
let backend = testing::backend(touch_only);
assert!(backend.has_touchscreen() && !backend.has_keys());
```

## `xpui_dessen::Device`

What the backend needs to know about the device, read from dessen.

```text
pub struct Device
```

### Fields

#### `xpui_dessen::Device::width`

The drawable area's width: the safe area, inside any bezel.

#### `xpui_dessen::Device::height`

The drawable area's height.

#### `xpui_dessen::Device::has_touch`

Whether taps and swipes arrive.

#### `xpui_dessen::Device::has_buttons`

Whether buttons arrive.

#### `xpui_dessen::Device::has_psram`

Whether the board has PSRAM, for an app that keeps more when it
has room (a manifest's `"requires"` keeps out one that cannot run
without it).

#### `xpui_dessen::Device::hint_height`

The height of the band along the bottom where the host draws button hints,
from `dsn_device`; 0 where it shows none (a touch board, a board without keys,
or keys not along the bottom as the screen is turned). The backend keeps that
band clear and hands the host each action's label with `dsn_button_hints`; the
host draws them in its own look, over its own keys. Where it is 0 no band is
reserved and no hints are asked for.

### Reading the device

#### `xpui_dessen::Device::read`

The running device, from `dsn_screen` and `dsn_device`.

```text
pub fn read() -> Device
```

## `xpui_dessen::main!`

Writes the app's entry point: installs the backend, builds the app with `$app`, a `fn() -> xpui::App`, and runs it until it finishes.

```text
macro_rules! main
```

```text
fn app() -> xpui::App {
    xpui::App::new(Hello)
}
xpui_dessen::main!(app);
```

`$app` runs after the backend is installed, so it may measure text or read the
theme while it builds the first screen. The app then needs no `unsafe` of its
own and can `#![forbid(unsafe_code)]`.

## `xpui_dessen::Installed`

The installed backend, as `install` hands it to `run`.

```text
pub struct Installed
```

The app passes it from `install` to `run`, as [`main!`](#xpui_dessenmain) does,
and can do nothing else with it.

**Example — the token is no canvas**

```rust,compile_fail,E0599
use xpui::{Point, Rect};
use xpui::host::Surface;

let installed = xpui_dessen::install();
installed.fill_rect(Rect::new(0, 0, 10, 10), true);
```

**Example — nor is there another way to a backend**

```rust,compile_fail,E0624
use xpui_dessen::{Backend, Device};

let backend = Backend::new(Device::read());
```

## `xpui_dessen::install`

Builds a backend for the running device and installs it as `xpui`'s host.

```text
pub fn install() -> Installed
```

Call it once, before the first screen is built; `main!` does. The backend lives
for the rest of the app: in a `static` when it is linked (`--cfg
xpui_static_host`, as every dessen app is), leaked onto the heap when it is
installed.

## `xpui_dessen::run`

Runs `app` until its last screen finishes, then returns 0 for the app to exit with.

```text
pub fn run(installed: Installed, app: App) -> i32
```

Paints the first frame, then for each dessen event feeds its frames and
refreshes the panel when anything repainted. An event, and a frame that reached
the panel, are followed by a quiet frame, and so on while they repaint: a
screen can show "Connecting" from `update` and make the call that blocks from
`tick`, which dessen would otherwise not run until the next event. Back on the
root screen finishes it, which is how a dessen app is expected to quit.

**A frame runs when an event arrives, and after one that repainted.**
`dsn_wait_event` blocks, and dessen has no timer event, so `Screen::tick` is
called once per event (a key, a tap, each step of a hold), once after each
event, and once after each frame that reached the panel, never on a clock: a
reply that arrives on its own is noticed at the next input. Each frame that
repainted is handed to the firmware before the app runs on, so what it shows is
on the panel before the next frame blocks.

**Work that blocks shows its progress through XPUI, never by drawing.** Work
made of calls that each block is the screen's state, one step a frame: `update`
moves to the next step and returns, the frame shows its words, and the quiet
frame after it calls `tick`, which hands that step's message to `update` to
make the one call. The `xpui-components` skill's `waiting-and-lists.md` has the
example, compiled. One call that reports how it goes in words puts up a
`Popup` with `show()` and says each step with `ShownPopup::message`; one with a
percentage, `ShownPopup::progress`. An app has no call that draws or refreshes
the panel itself.

**Example — the app ends when Back leaves its only screen**

```rust
use xpui::{App, NavigationScreen, Screen, Text, View, vstack};
use xpui_dessen::testing;

struct Hello;
impl Screen for Hello {
    type Message = ();
    fn body(&self) -> impl View<()> {
        NavigationScreen::new(vstack![0; Text::new("Hello")])
    }
    fn update(&mut self, _message: ()) {}
}

let _guard = testing::lock();
let installed = xpui_dessen::install();
testing::events(&[dessen::DSN_EV_BACK as u32]);
assert_eq!(xpui_dessen::run(installed, App::new(Hello)), 0);
```

**See also:** [`input`](input.md)
