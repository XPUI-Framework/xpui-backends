# Changelog

## 0.2.0 (unreleased)

Breaking, to match xpui 0.2.0. Every crate in this workspace moves to 0.2.0. Each entry says what changes against 0.1.0.

### Migrating from 0.1.0

- An app that uses `xpui_dessen::main!` changes nothing for `main!` itself.
- Code that calls xpui-dessen's `install` and `run` itself passes what `install` returns to `run`: `let installed = install(); run(installed, app)`.
- A test that built a backend with `Backend::new(device)` calls `xpui_dessen::testing::backend(device)`; one that read the installed backend gets it with `testing::installed(installed)`.
- Where you named `xpui_dessen::status::status`'s type, write `StatusText<'static>`.
- A test that matches xpui-fui's `testing::Call::Popup` matches `Call::OptionPopup`.
- An app that called `system::dsn_refresh` to show its progress while it blocked (dessen-apps' readstats and sudoku do) shows it through XPUI instead: the work as the screen's state, one step a frame, `tick` handing each step's message to `update` (the `xpui-components` skill's `waiting-and-lists.md` has the example); or `Popup::new(..).show()`, with `ShownPopup::message(..)` for each step's words and `ShownPopup::progress(..)` for a share. Sudoku's "making a puzzle" is its first screen's state, with the puzzle made from `tick`.
- An app drops its own `dessen` dependency: remove the `dessen = …` line from its `Cargo.toml`; `dessen::heap!(…)` and `dessen::stack!(…)` become `xpui_dessen::heap!(…)` and `xpui_dessen::stack!(…)`; `dessen::dsn_…` and `dessen::DSN_…` become `xpui_dessen::system::…`. An app that called dessen's drawing (`dsn_fill_round`, `dsn_stroke`, `dsn_line`, `dsn_triangle`, …) draws through a `Canvas`'s `Pen` instead.

### Changed

- **xpui-dessen: a frame made while the app settles waits for the next refresh.** After an event, the frames `tick` makes until the screen is quiet are no longer refreshed one by one: the next refresh takes the last one along (a popup the next `tick` shows, the network sign), or it reaches the panel before a call xpui-dessen wraps blocks, or once the frames settle. A screen opened after a tap and the "Loading" popup its first `tick` shows reach the panel in one refresh, not two. The frame answering an event is still refreshed at once, so a tap shows what it selected before it acts.
- **xpui-dessen: `system::dsn_wifi_connect` shows no network sign.** It answers at once where Wi-Fi is up, and the sign drawn for that cost a refresh; a join draws nothing, so put up a `Popup` first where Wi-Fi may be down.

- **A held Confirm reaches `.on_long_press` from the keys.** xpui-dessen reads dessen's `DSN_EV_HELD`, which the firmware sets on a Confirm held past its own long press, into `input::Frame::long_pressed`, and answers xpui's `InputSource::long_pressed` from it: the focused control's long press is sent, as a finger's would be. The firmware decides the threshold. A firmware that never sets the mark changes nothing. `InputSource::double_pressed` stays `false` until a firmware reports a double press.
- **xpui-dessen's network calls show XPUI's network sign in the bar.** `system::dsn_wifi_connect`, `dsn_net_request` and `dsn_fetch_to_sd` call `xpui::host::set_network_activity` round dessen's own, so the sign is up while they block and down once they return, whatever they answer. Each answers what dessen's does; an app changes nothing.
- **xpui-dessen's `system::dsn_fetch_to_sd(request, dest)` takes a request**, as dessen's now does: a GET in `dsn_net_request`'s request text, `GET <url>` then a `Name: value` line for each header, so the headers (an `Authorization`) go with it, where it took a bare URL. A server's 401 or 403 is `system::DSN_ERR_DENIED`.
- **xpui-dessen refreshes the panel for a shown `Popup`:** `Surface::refresh` is `dsn_refresh`, so `Popup::show` puts the popup on the panel before the work that follows blocks.
- **xpui-dessen runs a quiet frame after every event**, where it ran one only after a frame that reached the panel, so `Screen::tick` is also called once after each event. Nothing for an application to change.
- **xpui-fui's recorded option dialog is `Call::OptionPopup`**, where it was `Call::Popup`, as xpui names the option popup.
- **Built against xpui 0.2.0.** Backends implement `xpui::host::Surface`, the host trait's new name, and answer xpui's new `has_keys` and `has_touchscreen`: xpui-dessen from the device it reads, xpui-fui from its `Platform`, xpui-embedded-graphics from how it was built.
- **xpui-dessen's `install` returns an `Installed`, which `run` takes,** where it returned the `&'static Backend` that `run` took. A token: it draws nothing and answers nothing, so an app reaches the panel only through its views.
- **xpui-dessen's linked backend is always present.** It is a zeroed static that `install` fills, so a host call does not check for an installed backend. `main!` installs it first, as before. In debug builds and tests, a host call before `install` panics with a message naming the fix; in release it draws nothing.
- **A second `install` re-reads the device**, where it kept the first backend.
- **`main!` builds the app in a function of its own.** What building the first screen takes leaves the stack before the app runs, where it sat in `main`'s frame under every frame.
- **`xpui_dessen::status::status` returns `StatusText<'static>`**, as xpui's text-taking widgets borrow their words. A call is unchanged.
- **`ThemeMetric::Stroke` is answered.** xpui-dessen answers it from `xpui_chrome::Metrics`, 0, a hairline, so it costs no image: an app sets a width with `.line_width`. xpui-fui answers 1, tag 17 of its C interface.
- **Every backend draws `Ink::LightGrey`**, xpui's new ink, which a focused control is highlighted with. xpui-dessen fills it in `DSN_LIGHT_GRAY`, as it fills `Ink::Grey`: CrossPoint's `LightGray`. xpui-embedded-graphics inks the even columns of the even rows, a quarter of the points, so black words stay legible on it, and its grey one pixel thin, which shows on every row. xpui-fui has no light grey of its own across its C interface, and draws its 50% grey in rows. The embedded-graphics screenshots with a focused control show the highlight where they showed the ring.
- **`ThemeMetric::Selection` and `SelectionOffset` are answered with 0**, xpui's highlight. xpui-dessen answers them from `xpui_chrome::Metrics`; xpui-fui answers 0 for tags 18 and 19 of its C interface, and `xpui_fui.h` lists them.
- **The backends drive a screen with `Driver::run_loop`**, xpui's new name for `loop_`.
- **The backends answer xpui's `Key`**, the hardware keys' new name, where `InputSource` took `Button`. No caller changes.
- **xpui-dessen's `Backend::device`, `input::HOLD_STEP_MS` and `input::EVENT_GAP_MS` are out of the documentation**, kept public for the crate's own tests. Nothing an app or a host calls names them.
- **An app reaches the device only through xpui-dessen.** It declares no `dessen` dependency and takes `main!`, `heap!`, `stack!` and `system` from `xpui-dessen`, so dessen's raw drawing, clipping and events, which belong to XPUI, are out of an app's reach. xpui-dessen turns on dessen's `rt` and `heap` features, which the app used to. The hidden `__dessen` re-export carries only what `main!`, `heap!` and `stack!` expand to, no longer all of dessen; a compile-fail test in `dessen/docs/reference/system.md` proves it.
- **xpui-dessen's `has_touch` answers whether this frame carries touch**, a tap, a finger held or a lift, where it answered whether the board has a touchscreen; `has_touchscreen` still answers that. The runtime no longer looks for touch on a frame a key brought.
- **A dessen app builds for `riscv32im-unknown-none-elf`**, which every dessen VM runs; a `riscv32imc` build is about a quarter smaller, but only a VM built with compressed instructions (dessen's `DVM_RVC=1`) runs it. The gate lints `xpui-dessen` for both, and for both as an app links it.

### Added

- `xpui_dessen::Device::has_psram`, read from `dsn_device` as the other flags are. A `Device` built by hand names it.
- **xpui-dessen: `library::draw_image(pen, path, area)`**, a 1-bit BMP on the card drawn into a `Canvas`'s area while it draws, at its own size, centred and cut to the canvas, through dessen's `image::draw`: it is read a strip of rows at a time through 512 bytes of stack, so the app's heap holds none of it. `false` for no file, a file that is no uncompressed 1-bit BMP (dessen's `Error::Format`) or one wider than 4,096 pixels (`Error::TooBig`). An app makes the BMP from a JPEG or a PNG with **`system::dsn_image_convert(src, dest, height)`**, dessen's call 55, which answers **`system::DSN_ERR_FORMAT`** for a picture the board cannot read. An app that does not call them links none of it. `testing::Op::Image` records the drawing, and `testing::Board::image` gives the BMP's size the doubles answer from.
- **xpui-dessen answers xpui's `InputSource::back_button`** with dessen's `dsn_back_button`, call 29: the firmware takes a tap on a pushed screen's back arrow and title as Back, also while a call blocks, so the arrow stops a download as the Back key does. `testing::Op::BackButton` records it.
- **The hint words for keys that walk a row.** xpui-dessen sends `Labels::axis_hints`, "Left" and "Right", for xpui's `HintWord::Left` and `Right`, which xpui asks for over Previous and Next while the focus walks a row, such as a tab bar's cells. xpui-fui's C host gets `*_word` 4 and 5 and its shim draws "Left" and "Right"; a firmware with a string table answers from it. A word newer than either draws the slot's standard label.
- **xpui-dessen: `system::DSN_ERR_CANCELLED`**, what `system::dsn_fetch_to_sd` answers when the reader stops a transfer (Back, Home); no file is kept. The board draws nothing for it: the app puts up its own popup first.
- **xpui-dessen:** `Installed`; `testing::backend(device)`, a backend that is not installed, for a test that calls the host directly; `testing::installed(installed)`, the backend behind an `Installed`.
- **xpui-fui:** `Platform::has_keys`, `true` unless overridden, and `Platform::has_touchscreen`, `false` unless overridden.
- **xpui-embedded-graphics:** `Backend::touch_only()`, for a device with no keys, and `Backend::with_touchscreen(bool)`. Keys are assumed, and no touchscreen, until called.
- **xpui-dessen:** `system`, the device's system calls an app may make, re-exported from dessen by name: storage, the network, the clock and time, randomness, battery, backlight, haptics, opening the system's own screens, text input, recents and covers, and cryptography, with their constants. The list is kept by hand: a call dessen adds needs an `xpui-backends` release before an app can make it. And `heap!` and `stack!`, dessen's own, through this crate.
- **xpui-dessen: a `touch` feature, on by default**, which turns on xpui's. An app for boards with keys only may leave it out with `default-features = false` on `xpui-dessen`; one image for every board keeps it. xpui-fui and xpui-embedded-graphics turn on xpui's `touch` themselves.

### Removed

- **xpui-dessen's `Backend::new`.** A test calls `testing::backend(device)`; an app is given its backend by `install`.
