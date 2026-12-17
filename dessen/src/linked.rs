//! The linked backend: one `static`, always there, filled by
//! [`install`](crate::install) before the first frame.
//!
//! Always there, so a host call reaches it with no check: a check on every
//! call cost each app about a kilobyte. A call before `install` finds a panel
//! of no size and draws nothing; [`main!`](crate::main) installs before it
//! builds the app.

use core::cell::Cell;

use xpui::Key;
use xpui_chrome::Metrics;

use crate::{Backend, Device, Frame};

impl Backend {
    /// The backend before [`install`](crate::install): a panel of no size,
    /// every field zero, so the linked `static` costs the image nothing (it
    /// is `.bss`).
    ///
    /// Its frame is the one non-default value: `Some(Key::Back)` is the
    /// all-zero `Option<Key>`, where `None` is not. Nothing reads it, as
    /// [`take`](Backend::take) puts the default in its place before any frame.
    pub(crate) const fn empty() -> Backend {
        Backend {
            device: Cell::new(Device {
                width: 0,
                height: 0,
                has_touch: false,
                has_buttons: false,
                has_psram: false,
                hint_height: 0,
            }),
            metrics: Cell::new(Metrics {
                top_padding: 0,
                header_height: 0,
                vertical_spacing: 0,
                spacing_small: 0,
                button_hints_height: 0,
                content_side_padding: 0,
                list_row_height: 0,
                list_row_height_with_subtitle: 0,
                list_row_gap: 0,
                selection_marker_width: 0,
                sub_header_height: 0,
                progress_bar_height: 0,
                min_touch_size: 0,
                slider_knob_width: 0,
                slider_knob_height: 0,
                slider_side_inset: 0,
                slider_track_height: 0,
                scrollbar_width: 0,
                scrollbar_inset: 0,
                dialog_border: 0,
                dialog_padding: 0,
                dialog_width_percent: 0,
            }),
            frame: Cell::new(Frame {
                button: Some(Key::Back),
                tap: None,
                held: None,
                released: false,
                swipe: xpui::SwipeDir::None,
                long_pressed: false,
            }),
            clock: Cell::new(0),
            sideways: Cell::new(false),
            #[cfg(feature = "inspect")]
            report: core::cell::RefCell::new([0; crate::canvas::REPORT_MAX]),
        }
    }

    /// Takes on `installed`'s device and chrome, and starts from an empty
    /// frame: what [`install`](crate::install) does to the linked backend.
    pub(crate) fn take(&self, installed: Backend) {
        self.device.set(installed.device.get());
        self.metrics.set(installed.metrics.get());
        self.frame.set(Frame::default());
    }
}

/// Where [`install`](super::install) puts the app's one backend.
#[cfg(any(xpui_static_host, test))]
pub(crate) struct Slot {
    backend: Backend,
    /// Whether [`install`](super::install) has filled the slot. Kept only
    /// where assertions run, so a release image is the slot and nothing more.
    #[cfg(debug_assertions)]
    installed: Cell<bool>,
}

#[cfg(any(xpui_static_host, test))]
impl Slot {
    /// The slot before [`install`](super::install): the empty backend.
    pub(crate) const fn empty() -> Slot {
        Slot {
            backend: Backend::empty(),
            #[cfg(debug_assertions)]
            installed: Cell::new(false),
        }
    }

    /// Fills the slot with `backend`'s device and chrome.
    pub(crate) fn install(&self, backend: Backend) {
        self.backend.take(backend);
        #[cfg(debug_assertions)]
        self.installed.set(true);
    }

    /// The backend. Where assertions run, a call before
    /// [`install`](super::install) fails here rather than drawing nothing; a
    /// release image checks nothing.
    #[inline(always)]
    pub(crate) fn backend(&self) -> &Backend {
        #[cfg(debug_assertions)]
        assert!(
            self.installed.get(),
            "the dessen backend is used before `install`; `main!` installs it first"
        );
        &self.backend
    }
}

#[cfg(xpui_static_host)]
// Safety: a dessen app is one thread with no interrupts, and `xpui` reads
// the host only from inside a frame, so no two accesses to the backend's
// cells can overlap.
unsafe impl Sync for Slot {}

#[cfg(xpui_static_host)]
pub(crate) static BACKEND: Slot = Slot::empty();

/// The backend, for every host call `xpui` makes.
#[cfg(xpui_static_host)]
#[inline(always)]
pub(crate) fn backend() -> &'static Backend {
    BACKEND.backend()
}

#[cfg(xpui_static_host)]
xpui::link_host!(backend());

#[cfg(test)]
mod tests {
    use xpui::host::Surface;
    use xpui_chrome::Labels;

    use super::Slot;
    use crate::{Backend, Device, Frame};

    /// A buttons-only portrait panel whose host shows hints.
    const PANEL: Device = Device {
        width: 480,
        height: 800,
        has_touch: false,
        has_buttons: true,
        has_psram: false,
        hint_height: 40,
    };

    #[test]
    fn an_empty_backend_is_a_panel_of_no_size() {
        let empty = Backend::empty();
        assert_eq!(
            empty.device(),
            Device {
                width: 0,
                height: 0,
                has_touch: false,
                has_buttons: false,
                has_psram: false,
                hint_height: 0,
            }
        );
        assert_eq!(empty.metrics().header_height, 0);
        assert_eq!(empty.metrics().list_row_height, 0);
    }

    #[test]
    fn taking_a_backend_takes_its_device_and_chrome() {
        let linked = Backend::empty();
        linked.take(Backend::new(PANEL));
        let fresh = Backend::new(PANEL);
        assert_eq!(linked.device(), PANEL);
        assert_eq!(linked.metrics(), fresh.metrics());
        assert_eq!(
            linked.labels(),
            Labels::for_panel(PANEL.width, PANEL.height)
        );
    }

    #[test]
    fn taking_a_backend_starts_from_an_empty_frame() {
        let linked = Backend::empty();
        assert_ne!(
            linked.frame.get(),
            Frame::default(),
            "the empty frame is all zeros, not the default"
        );
        linked.take(Backend::new(PANEL));
        assert_eq!(linked.frame.get(), Frame::default());
    }

    #[test]
    #[should_panic(
        expected = "the dessen backend is used before `install`; `main!` installs it first"
    )]
    fn a_host_call_before_install_fails_loudly() {
        let slot = Slot::empty();
        let _ = slot.backend().screen_size();
    }

    #[test]
    fn a_host_call_after_install_reaches_the_device() {
        let slot = Slot::empty();
        slot.install(Backend::new(PANEL));
        assert_eq!(slot.backend().device(), PANEL);
    }
}
