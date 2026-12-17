//! Input: a dessen event, turned into the frames `xpui` polls.
//!
//! Dessen hands an app one finished event at a time (a button, a tap, a long
//! press, a swipe), where `xpui` polls a snapshot every frame and times holds
//! itself. So one event becomes one frame, except a long press: `xpui` fires
//! one when a finger stays down past its threshold, so it becomes three held
//! frames a quarter second apart, then the lift. The lift completes a tap
//! where the finger was, as a real one does; `xpui` swallows it after a hold
//! that fired, and reads it as a tap where nothing answered the hold.
//!
//! The clock those frames read is the backend's own, advanced only here. A
//! wall clock would see the four frames as instantaneous, and `xpui` would
//! never cross its threshold.

use dessen::{
    DSN_EV_BACK, DSN_EV_CONFIRM, DSN_EV_HELD, DSN_EV_LONG_PRESS, DSN_EV_NEXT, DSN_EV_PREV,
    DSN_EV_SIDEWAYS, DSN_EV_SWIPE_DOWN, DSN_EV_SWIPE_LEFT, DSN_EV_SWIPE_RIGHT, DSN_EV_SWIPE_UP,
    DSN_EV_TAP, ev_type, ev_x, ev_y,
};
use xpui::host::{Clock, InputSource};
use xpui::{Key, Point, Rect, SwipeDir};

use crate::Backend;
use crate::calls::dsn_back_button;

/// The step between the held frames of a long press, in milliseconds.
///
/// Two steps reach `xpui`'s 500 ms threshold; each stays under its 500 ms
/// guard against a loop that went blind, so the hold reads as continuous.
#[doc(hidden)]
pub const HOLD_STEP_MS: u32 = 250;

/// How far the clock moves before each event, in milliseconds.
///
/// Further than any of `xpui`'s guards, so no hold or repeat is ever credited
/// across two separate events.
#[doc(hidden)]
pub const EVENT_GAP_MS: u32 = 1000;

/// One frame of input, as [`InputSource`] answers it.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Frame {
    /// The button pressed and released this frame.
    pub button: Option<Key>,
    /// A completed tap.
    pub tap: Option<Point>,
    /// A finger resting here.
    pub held: Option<Point>,
    /// The finger lifted this frame.
    pub released: bool,
    /// A swipe this frame.
    pub swipe: SwipeDir,
    /// The button was held past the firmware's long press: a Confirm marked
    /// `DSN_EV_HELD`.
    pub long_pressed: bool,
}

/// The frames one dessen event becomes, and how many of the four are used.
///
/// An event this backend does not know becomes no frames, rather than a
/// frame of nothing that would still advance `xpui`'s state.
pub fn frames(event: u32) -> ([Frame; 4], usize) {
    let mut out = [Frame::default(); 4];
    let Some((held, point, last)) = decode(event) else {
        return (out, 0);
    };
    for frame in out.iter_mut().take(held) {
        frame.held = Some(point);
    }
    if let Some(frame) = out.get_mut(held) {
        *frame = last;
    }
    (out, held + 1)
}

/// What one dessen event becomes: `held` frames of a finger resting at
/// `point`, then `last`; `None` for an event this backend does not know.
///
/// [`frames`] spelled out, for the loop that feeds them: an array of frames
/// built and copied per event costs every app a few hundred bytes of copies.
pub(crate) fn decode(event: u32) -> Option<(usize, Point, Frame)> {
    let point = Point::new(ev_x(event), ev_y(event));
    let mut last = Frame::default();
    let mut held = 0;
    let sideways = event & DSN_EV_SIDEWAYS != 0;
    match ev_type(event) {
        // The firmware times its own keys, and marks a Confirm held past its
        // long press: xpui then sends the focused control's long press.
        DSN_EV_CONFIRM => {
            last.button = Some(Key::Confirm);
            last.long_pressed = event & DSN_EV_HELD != 0;
        }
        DSN_EV_BACK => last.button = Some(Key::Back),
        // Left and Right arrive as Prev and Next marked sideways; a firmware
        // that does not mark them sends every key as Up or Down.
        DSN_EV_PREV if sideways => last.button = Some(Key::Left),
        DSN_EV_NEXT if sideways => last.button = Some(Key::Right),
        DSN_EV_PREV => last.button = Some(Key::Up),
        DSN_EV_NEXT => last.button = Some(Key::Down),
        // The lift completes a tap where the finger was, after three held
        // frames for a long press.
        DSN_EV_TAP | DSN_EV_LONG_PRESS => {
            if ev_type(event) == DSN_EV_LONG_PRESS {
                held = 3;
            }
            last.tap = Some(point);
            last.released = true;
        }
        DSN_EV_SWIPE_UP => last.swipe = SwipeDir::Up,
        DSN_EV_SWIPE_DOWN => last.swipe = SwipeDir::Down,
        DSN_EV_SWIPE_LEFT => last.swipe = SwipeDir::Left,
        DSN_EV_SWIPE_RIGHT => last.swipe = SwipeDir::Right,
        _ => return None,
    }
    Some((held, point, last))
}

impl Backend {
    /// Makes `frame` the input `xpui` sees, advancing the clock by `step` ms.
    pub(crate) fn set_frame(&self, frame: Frame, step: u32) {
        self.clock.set(self.clock.get().wrapping_add(step));
        if matches!(frame.button, Some(Key::Left | Key::Right)) {
            self.sideways.set(true);
        }
        self.frame.set(frame);
    }

    fn frame(&self) -> Frame {
        self.frame.get()
    }
}

impl InputSource for Backend {
    fn was_pressed(&self, button: Key) -> bool {
        self.frame().button == Some(button)
    }

    fn is_pressed(&self, _button: Key) -> bool {
        false // a dessen button event is a completed press: nothing stays down
    }

    fn long_pressed(&self, button: Key) -> bool {
        let frame = self.frame();
        frame.long_pressed && frame.button == Some(button)
    }

    fn was_released(&self, button: Key) -> bool {
        self.frame().button == Some(button)
    }

    fn has_touch(&self) -> bool {
        // This frame, not the board: a key frame on a touch board carries none.
        let frame = self.frame();
        frame.tap.is_some() || frame.held.is_some() || frame.released
    }

    fn has_keys(&self) -> bool {
        self.device().has_buttons
    }

    fn has_touchscreen(&self) -> bool {
        self.device().has_touch
    }

    fn has_left_right_keys(&self) -> bool {
        // Not knowable up front: true from the first sideways key, so a
        // firmware that never sends one keeps Confirm opening value controls.
        self.sideways.get()
    }

    fn tap(&self) -> Option<Point> {
        self.frame().tap
    }

    fn touch_held(&self) -> Option<Point> {
        self.frame().held
    }

    fn touch_released(&self) -> bool {
        self.frame().released
    }

    fn swipe(&self) -> SwipeDir {
        self.frame().swipe
    }

    fn was_back_gesture(&self) -> bool {
        false // the firmware keeps the back gesture: holding Back leaves the app
    }

    fn was_home_gesture(&self) -> bool {
        false
    }

    /// `dsn_back_button`: the firmware takes a tap there as Back, also while
    /// a call blocks, so the bar's arrow stops a download.
    fn back_button(&self, rect: Rect) {
        dsn_back_button(rect.x(), rect.y(), rect.width(), rect.height());
    }
}

impl Clock for Backend {
    fn millis(&self) -> u32 {
        self.clock.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Device, testing};

    #[test]
    fn a_touch_board_carries_touch_only_on_frames_with_a_finger() {
        let backend = testing::backend(Device {
            width: 480,
            height: 800,
            has_touch: true,
            has_buttons: true,
            has_psram: false,
            hint_height: 0,
        });
        let point = Point::new(10, 20);
        let key = Frame {
            button: Some(Key::Confirm),
            ..Frame::default()
        };
        let held = Frame {
            held: Some(point),
            ..Frame::default()
        };
        let lift = Frame {
            tap: Some(point),
            released: true,
            ..Frame::default()
        };
        for (frame, touch) in [(key, false), (held, true), (lift, true)] {
            backend.set_frame(frame, 0);
            assert_eq!(backend.has_touch(), touch, "{frame:?}");
            assert!(backend.has_touchscreen(), "the board keeps its touchscreen");
        }
    }
}
