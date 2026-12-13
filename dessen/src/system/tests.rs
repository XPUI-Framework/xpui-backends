//! The network's calls said to XPUI, seen through the paint each end asks
//! for: XPUI's sign is up while a call blocks, and down once it returns.

use super::signed;
use xpui::host::set_network_activity;
use xpui::testing;

/// XPUI's test host, the sign down.
fn fresh() {
    testing::install();
    testing::reset();
}

/// Whether XPUI's sign was up: taking it down asks for one paint.
fn was_up() -> bool {
    let before = testing::updates();
    set_network_activity(false);
    testing::updates() == before + 1
}

#[test]
fn a_call_that_blocks_has_the_sign_up_while_it_runs_and_down_after() {
    fresh();
    let mut inside = false;
    let answer = signed(|| {
        inside = was_up();
        set_network_activity(true);
        -3
    });
    assert_eq!(answer, -3, "dessen's answer, unchanged");
    assert!(inside, "up while it blocks");
    assert!(!was_up(), "down once it returns");
}

#[test]
fn a_call_refused_for_a_background_download_leaves_the_sign_up() {
    fresh();
    set_network_activity(true);
    assert_eq!(signed(|| super::DSN_ERR_BUSY), super::DSN_ERR_BUSY);
    assert!(was_up(), "the download still has it");
}

#[test]
fn a_background_download_has_the_sign_up_from_its_start_to_its_end() {
    use super::{DSN_ERR_CANCELLED, DSN_ERR_INVALID, DSN_PENDING, begun, settled};
    fresh();
    assert_eq!(begun(DSN_ERR_INVALID), DSN_ERR_INVALID);
    assert!(!was_up(), "not for one refused");
    assert_eq!(begun(0), 0);
    assert_eq!(settled(DSN_PENDING), DSN_PENDING);
    assert!(was_up(), "up while it runs");
    set_network_activity(true);
    assert_eq!(settled(DSN_ERR_CANCELLED), DSN_ERR_CANCELLED);
    assert!(!was_up(), "down at its end");
}
