//! An [`xpui`] backend for **dessen** apps.
//!
//! Dessen runs small sandboxed RV32IM apps inside CrossPoint and FreeInk
//! reader firmware, launched from the SD card. An app reaches the device only
//! through dessen's calls, which the firmware forwards to FreeInkUI's
//! `DrawTarget`; this crate answers `xpui`'s host traits with those calls, and
//! takes `Chrome` from [`xpui_chrome`]. One `app.bin` then runs on every
//! board, whatever its chip, because the chip only ever runs the VM.
//!
//! An app names a function building its [`App`] with [`main!`], which
//! installs the backend and hands the app to [`run`], which owns the loop:
//! wait for an event, feed it as frames, repaint if anything changed. See
//! `README.md` for a whole app.
//!
//! Built with `--cfg xpui_static_host`, as every dessen app is, the backend is
//! linked rather than installed: it lives in a `static` that is always there,
//! empty until [`install`] fills it, and `xpui` reaches each method by name, so
//! an app carries only the drawing it uses and no host call checks for it.

#![cfg_attr(target_os = "none", no_std)]
#![deny(missing_docs)]

extern crate alloc;

#[cfg(not(xpui_static_host))]
use alloc::boxed::Box;
use core::cell::Cell;
use core::sync::atomic::{AtomicBool, Ordering};

use dessen::DSN_FONT_BODY;
use xpui::App;
use xpui_chrome::{Labels, Metrics};

mod calls;
mod canvas;
mod chrome;
pub mod input;
pub mod library;
pub mod status;
#[cfg(not(target_arch = "riscv32"))]
pub mod testing;

use calls::{dsn_device, dsn_refresh, dsn_screen, dsn_wait_event};
use input::{EVENT_GAP_MS, Frame, HOLD_STEP_MS};

/// What the backend needs to know about the device, read from dessen.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Device {
    /// The drawable area's width: the safe area, inside any bezel.
    pub width: i32,
    /// The drawable area's height.
    pub height: i32,
    /// Whether taps and swipes arrive.
    pub has_touch: bool,
    /// Whether buttons arrive.
    pub has_buttons: bool,
    /// Whether the board has PSRAM, for an app that keeps more when it
    /// has room (a manifest's `"requires"` keeps out one that cannot run
    /// without it).
    pub has_psram: bool,
    /// The height of the band along the bottom where the host draws button
    /// hints, from `dsn_device`; 0 where it shows none (a touch board, a board
    /// without keys, or keys not along the bottom as the screen is turned).
    /// The backend keeps that band clear and hands the host each action's
    /// label with `dsn_button_hints`; the host draws them in its own look, over
    /// its own keys. Where it is 0 no band is reserved and no hints are asked
    /// for.
    pub hint_height: i32,
}

impl Device {
    /// The running device, from `dsn_screen` and `dsn_device`.
    pub fn read() -> Device {
        let packed = dsn_screen();
        // dsn_device_info: has_touch at byte 18, has_buttons at 19,
        // has_psram at 21, hint_height at 22 (see sdk/dessen_abi.h).
        let mut info = [0u8; 24];
        let filled = dsn_device(&mut info) as usize;
        Device {
            width: (packed >> 16) as i32,
            height: (packed & 0xffff) as i32,
            has_touch: filled >= 20 && info[18] != 0,
            has_buttons: filled < 20 || info[19] != 0,
            has_psram: filled >= 22 && info[21] != 0,
            hint_height: if filled >= 24 {
                i32::from(u16::from_le_bytes([info[22], info[23]]))
            } else {
                0
            },
        }
    }
}

/// An `xpui` host over dessen's calls.
///
/// What it knows of the device sits in cells, so the linked backend can be a
/// `static` built before the device is read and filled in by [`install`].
pub struct Backend {
    device: Cell<Device>,
    metrics: Cell<Metrics>,
    frame: Cell<Frame>,
    clock: Cell<u32>,
    sideways: Cell<bool>,
    /// Where a report is put together for `dsn_describe`: here rather than
    /// on the stack, deep in a render, so a test build needs no more stack
    /// than the shipped one.
    #[cfg(feature = "inspect")]
    report: core::cell::RefCell<[u8; canvas::REPORT_MAX]>,
}

// Safety: a dessen app is one thread with no interrupts, and `xpui` reads the
// host only from inside a frame, so no two accesses to the cells can overlap.
// Only an installed host must be `Sync`; a linked one is reached by name.
#[cfg(not(xpui_static_host))]
unsafe impl Sync for Backend {}

impl Backend {
    /// A backend for `device`, with chrome sized to its panel.
    pub(crate) fn new(device: Device) -> Backend {
        // The host draws the hints, in its own look; the backend only keeps
        // its band clear. Where it shows none, the content gains the space.
        let mut metrics = Metrics::for_panel(device.width, device.height).without_button_hints();
        metrics.button_hints_height = device.hint_height.clamp(0, device.height);
        // The screen standards' bar: one line of body text, 8 px above and below.
        metrics.header_height = calls::dsn_line_height(DSN_FONT_BODY) + 16;
        Backend {
            device: Cell::new(device),
            metrics: Cell::new(metrics),
            frame: Cell::new(Frame::default()),
            clock: Cell::new(0),
            sideways: Cell::new(false),
            #[cfg(feature = "inspect")]
            report: core::cell::RefCell::new([0; canvas::REPORT_MAX]),
        }
    }

    /// The device this backend was built for.
    #[doc(hidden)]
    pub fn device(&self) -> Device {
        self.device.get()
    }

    /// The chrome's sizes for this device.
    pub(crate) fn metrics(&self) -> Metrics {
        self.metrics.get()
    }

    /// The hint words for this device's panel.
    pub(crate) fn labels(&self) -> Labels {
        let device = self.device.get();
        Labels::for_panel(device.width, device.height)
    }
}

/// The installed backend, as [`install`] hands it to [`run`].
///
/// A token: it draws nothing and answers nothing, so an app reaches the panel
/// only through its views. A test reaches the backend behind it with
/// [`testing::installed`].
#[derive(Clone, Copy)]
pub struct Installed {
    backend: &'static Backend,
}

/// Builds a backend for the running device and installs it as `xpui`'s host.
///
/// Call it once, before the first screen is built; [`main!`] does. The
/// backend lives for the rest of the app: in a `static` when it is linked
/// (`--cfg xpui_static_host`), leaked onto the heap when it is installed.
pub fn install() -> Installed {
    #[cfg(xpui_static_host)]
    {
        // A second call reads the same device again.
        linked::BACKEND.install(Backend::new(Device::read()));
        Installed {
            backend: linked::backend(),
        }
    }
    #[cfg(not(xpui_static_host))]
    {
        let backend: &'static Backend = Box::leak(Box::new(Backend::new(Device::read())));
        // Safety: once, at startup, before any frame; a dessen app has one thread.
        unsafe { xpui::host::install(backend) };
        Installed { backend }
    }
}

#[cfg(any(xpui_static_host, test))]
mod linked;

/// Writes the app's entry point: installs the backend, builds the app with
/// `$app`, a `fn() -> xpui::App`, and runs it until it finishes.
///
/// ```text
/// fn app() -> xpui::App {
///     xpui::App::new(Hello)
/// }
/// xpui_dessen::main!(app);
/// ```
///
/// `$app` runs after the backend is installed, so it may measure text or read
/// the theme while it builds the first screen.
#[macro_export]
macro_rules! main {
    ($app:path) => {
        fn __xpui_dessen_main() -> i32 {
            let installed = $crate::install();
            $crate::run(installed, __xpui_dessen_app($app))
        }
        // The app built in a frame of its own: what building the first screen
        // takes is off the stack before the app runs, not held in `main`'s
        // frame under every frame the app ever walks.
        #[inline(never)]
        fn __xpui_dessen_app<Built>(app: fn() -> Built) -> Built {
            app()
        }
        $crate::__dessen::main!(__xpui_dessen_main);
    };
}

/// Sets aside the app's heap, `$size` bytes, for everything `alloc` takes.
///
/// ```text
/// xpui_dessen::heap!(2048);
/// ```
///
/// dessen's own `heap!`: an app reaches dessen only through this crate.
#[macro_export]
macro_rules! heap {
    ($size:expr) => {
        $crate::__dessen::heap!($size);
    };
}

/// Sets the app's stack, `$bytes` bytes, in the image header the firmware
/// reads.
///
/// ```text
/// xpui_dessen::stack!(2560);
/// ```
///
/// dessen's own `stack!`: an app reaches dessen only through this crate.
#[macro_export]
macro_rules! stack {
    ($bytes:expr) => {
        $crate::__dessen::stack!($bytes);
    };
}

/// What this crate's macros expand to of dessen's, and nothing else: an app
/// takes the device through [`system`], never dessen itself.
#[doc(hidden)]
pub mod __dessen {
    pub use dessen::heap;
    #[cfg(target_arch = "riscv32")]
    pub use dessen::{main, stack};
}

pub mod system;

// dessen's app-side layer, plain Rust over the calls: requests and downloads
// (`http`), the app's own files (`files`), what the board must have (`app`)
// and the `Error` they return. Re-exported as `system`'s calls are, so an app
// reaches them through this crate alone.
#[cfg(target_arch = "riscv32")]
#[doc(no_inline)]
pub use dessen::app;
#[doc(no_inline)]
pub use dessen::{Error, files, http};

/// Runs `app` until its last screen finishes, then returns 0 for the app to
/// exit with.
///
/// Paints the first frame, then for each dessen event feeds its frames and
/// refreshes the panel when anything repainted. An event, and a frame that
/// reached the panel, are followed by a quiet frame, and so on while they
/// repaint: a screen can show "Connecting" from `update` and make the call
/// that blocks from `tick`, which dessen would otherwise not run until the
/// next event. Back on the root screen finishes it, which is how a dessen
/// app is expected to quit. An event of 0
/// also ends the loop: dessen never sends one, the host doubles do when their
/// script runs out.
pub fn run(installed: Installed, mut app: App) -> i32 {
    let backend = installed.backend;
    // Once, or twice for a splash: it reaches the panel before what it
    // stands for is built.
    loop {
        app.render();
        refresh_panel();
        if !app.load() {
            break;
        }
    }
    settle(&mut app);
    while app.is_running() {
        let event = dsn_wait_event();
        if event == 0 {
            break;
        }
        if let Some((held, point, last)) = input::decode(event) {
            // The clock jumps before an event's first frame, and moves a
            // hold's step before each one after it.
            let mut step = EVENT_GAP_MS;
            for _ in 0..held {
                let frame = Frame {
                    held: Some(point),
                    ..Frame::default()
                };
                backend.set_frame(frame, step);
                app.tick();
                step = HOLD_STEP_MS;
            }
            backend.set_frame(last, step);
            app.tick();
        }
        backend.set_frame(Frame::default(), 0);
        if app.render_if_dirty() {
            refresh_panel();
        }
        // After an event that repainted nothing too, or a screen that let
        // the event's frame act first would wait for the next event.
        settle(&mut app);
    }
    0
}

/// Quiet frames after an event or one that reached the panel, until one
/// repaints nothing.
///
/// A frame made here is owed to the panel rather than refreshed at once: on
/// e-paper each refresh costs most of a second. The next refresh takes it
/// along: a [`Popup`](xpui::Popup) the next frame's `tick` shows (the
/// screen and the popup in one), or the network sign. Else it reaches the
/// panel before a call this crate wraps blocks ([`flush`]), or once the
/// frames settle, before the app waits. A frame answering an event is
/// refreshed at once, so a tap shows what it selected before it acts.
fn settle(app: &mut App) {
    while app.is_running() {
        app.tick();
        if !app.render_if_dirty() {
            break;
        }
        OWED.store(true, Ordering::Relaxed);
    }
    flush();
}

/// A frame [`settle`] made that has not reached the panel yet. Load and
/// store only: a device has one thread.
static OWED: AtomicBool = AtomicBool::new(false);

/// Hands the frame to the panel, with what it owed.
pub(crate) fn refresh_panel() {
    OWED.store(false, Ordering::Relaxed);
    dsn_refresh();
}

/// The frame settling owes, on the panel now: before a call that blocks,
/// so what the screen says is shown while it runs.
pub(crate) fn flush() {
    if OWED.load(Ordering::Relaxed) {
        refresh_panel();
    }
}

#[cfg(doctest)]
mod guides {
    #[doc = include_str!("../README.md")]
    pub mod readme {}
    #[doc = include_str!("../docs/coverage.md")]
    pub mod coverage {}
    #[doc = include_str!("../docs/reference.md")]
    pub mod reference {}
    #[doc = include_str!("../docs/reference/backend.md")]
    pub mod reference_backend {}
    #[doc = include_str!("../docs/reference/input.md")]
    pub mod reference_input {}
    #[doc = include_str!("../docs/reference/board.md")]
    pub mod reference_board {}
    #[doc = include_str!("../docs/reference/testing.md")]
    pub mod reference_testing {}
    #[doc = include_str!("../docs/reference/system.md")]
    pub mod reference_system {}
}
