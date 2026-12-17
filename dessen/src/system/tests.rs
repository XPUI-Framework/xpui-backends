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
