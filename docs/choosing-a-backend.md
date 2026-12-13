# Choosing a backend

Which of the three backends you want depends on one question: does something
already own your panel?

## No — I have a `DrawTarget`

Take [`xpui-embedded-graphics`](../embedded_graphics/). It draws every pixel
itself through any [`embedded-graphics`](https://crates.io/crates/embedded-graphics) `DrawTarget` — a driver crate for an
e-paper panel, an OLED over SPI, a colour TFT, the desktop simulator's window.
It supplies `Surface` and `TextMetrics` from the [u8g2](https://github.com/olikraus/u8g2) faces it ships, takes
`Chrome` from `xpui-chrome`, and takes `InputSource` and `Clock` from whatever
you feed it. Nothing else has to exist: a bare-metal firmware with a panel
driver and a button poll is a complete host.

It is monochrome by design and generic over `PixelColor` anyway: a `Palette`
of two colours maps ink and background onto whatever the panel takes.

## Yes — a C++ firmware draws through FreeInkUI

Take [`xpui-fui`](../fui/). A firmware that already owns the screen and paints
its own screens through [FreeInkUI](https://github.com/Free-Ink/freeink-sdk/tree/main/libs/ui/FreeInkUI) has a component library that knows what a
list row, a dialog and a slider look like. The backend calls that library over
a C ABI, so a Rust screen and a native one come out as the same pixels, in the
user's theme, with no second drawing path. The firmware supplies input and the
clock through one trait, `Platform`, and compiles two C++ sources: the shim
and FreeInkUI's own `src/FreeInkUI.cpp`, as
[`fui/docs/firmware.md`](../fui/docs/firmware.md) sets out.

A firmware with its own themed renderer can implement the same ABI itself
rather than binding to FreeInkUI; that is a supported path, not a fork.

## Yes — and my code is a dessen app

Take [`xpui-dessen`](../dessen/). [Dessen](https://github.com/Free-Ink/dessen)
runs small sandboxed RV32IM binaries inside CrossPoint and FreeInk firmware,
launched from the SD card instead of flashed. The firmware owns the panel and
draws through FreeInkUI; an app reaches it only through dessen's system calls.
The backend answers `Surface` and `TextMetrics` with those calls, takes
`Chrome` from `xpui-chrome`, and turns each finished dessen event into the
frames `InputSource` and `Clock` answer. Apps build for
`riscv32imc-unknown-none-elf` (the VM still runs `riscv32im`), and one
`app.bin` runs on every board, whatever
its chip. [`dessen/docs/coverage.md`](../dessen/docs/coverage.md) lists what
dessen cannot do yet, clipping first.

## Writing a fourth

`xpui`'s [`docs/writing-a-backend.md`](https://github.com/XPUI-Framework/xpui-framework/blob/main/docs/writing-a-backend.md)
is the path through the five traits, and the obligations the compiler cannot
check sit on the methods that carry them: `draw_text` takes a top-left origin,
not a baseline, and a font id of `0` means none, so a backend whose own
handles start at 0 offsets them. Both are wrong in a way that compiles. [`xpui-screenshot`](../screenshot/)
is how a new backend proves what it painted, and [`xpui-abi-check`](../abi-check/)
is how one that crosses a C boundary proves its signatures agree.
