//! The board's clock and battery, for a status line.

use xpui::{ClockFormat, StatusText};

use crate::calls::{dsn_battery, dsn_clock};

/// The time on the board's clock, as hour (0 to 23) and minute; `None` when
/// it has none, or it was never set.
pub fn clock() -> Option<(u8, u8)> {
    // dsn_clock_t: u16 year, then month, day, hour, minute, second bytes.
    let mut clock = [0u8; 8];
    if dsn_clock(&mut clock) < 0 || clock[0] | clock[1] == 0 {
        return None;
    }
    Some((clock[4], clock[5]))
}

/// The battery's charge in percent; `None` when the board does not say.
pub fn battery() -> Option<u8> {
    // The percent is the low byte; the power state sits above it.
    let battery = dsn_battery();
    (battery >= 0).then(|| (battery & 0xff).min(100) as u8)
}

/// A status line with whichever of the time and the charge the board has,
/// the time shown as `format`: the reader's choice, which the app keeps.
pub fn status(format: ClockFormat) -> StatusText<'static> {
    let mut status = StatusText::new();
    if let Some((hour, minute)) = clock() {
        status = status.clock(hour, minute, format);
    }
    if let Some(percent) = battery() {
        status = status.battery(percent);
    }
    status
}
