//! What an app may ask of the device beyond the screen.
//!
//! Storage, the network, the clock, randomness, opening the system's own
//! screens, and the cryptography the firmware offers: dessen's own calls and
//! constants, re-exported one by one, so an app depends on this crate alone.
//!
//! Drawing, clipping, events, the button hints, the screen's size, the text
//! metrics and `dsn_exit` are not here: XPUI owns the screen and the app's
//! life, and an app draws through its views, a `Canvas`'s pen or a node's
//! `Renderer`. An app declares no `dessen` dependency of its own, so these
//! names are its only way to the device.
//!
//! The list is kept by hand: a call dessen adds is not an app's until it is
//! named here, so it needs an `xpui-backends` release first. The calls exist
//! only on the VM, `riscv32imc` or `riscv32im`.

#[cfg(target_arch = "riscv32")]
pub use dessen::{
    dsn_accel, dsn_aes_cbc, dsn_backlight, dsn_backlight_get, dsn_battery, dsn_book_cover,
    dsn_book_progress, dsn_clock, dsn_device, dsn_device_id, dsn_fs_app_dir, dsn_fs_delete,
    dsn_fs_list, dsn_fs_read, dsn_fs_read_at, dsn_fs_write, dsn_haptic, dsn_hash,
    dsn_image_convert, dsn_keystore, dsn_locale, dsn_open_app, dsn_open_book, dsn_open_browser,
    dsn_open_home, dsn_open_settings, dsn_pkcs12_parse, dsn_random, dsn_random_bytes,
    dsn_recent_shelf, dsn_recents, dsn_rsa_decrypt, dsn_rsa_encrypt, dsn_rsa_keygen, dsn_rsa_sign,
    dsn_text_input, dsn_time,
};

/// dessen's `dsn_wifi_connect`, with no network sign.
///
/// It answers at once where Wi-Fi is up, and a sign drawn for that would
/// cost a refresh. A join blocks for seconds and the board draws nothing: put up a
/// [`Popup`](xpui::Popup) with [`show`](xpui::Popup::show) first where
/// Wi-Fi may be down. The frame the screen owes reaches the panel first.
#[cfg(target_arch = "riscv32")]
pub fn dsn_wifi_connect() -> i32 {
    crate::flush();
    dessen::dsn_wifi_connect()
}

/// dessen's `dsn_fetch_to_sd`, XPUI's network sign in the bar while it
/// blocks.
///
/// `request` is a GET in [`dsn_net_request`]'s request text, `GET <url>`
/// then a `Name: value` line for each header, so the headers (an
/// `Authorization`) go with it. A server's 401 or 403 is
/// [`DSN_ERR_DENIED`]. The board draws nothing while it runs, and nothing of
/// the app runs: put up a [`Popup`](xpui::Popup) with
/// [`show`](xpui::Popup::show) first. Back and Home stop it:
/// [`DSN_ERR_CANCELLED`], no file kept.
#[cfg(target_arch = "riscv32")]
pub fn dsn_fetch_to_sd(request: &[u8], dest: &[u8]) -> i32 {
    signed(|| dessen::dsn_fetch_to_sd(request, dest))
}

/// dessen's `dsn_net_request`, XPUI's network sign in the bar while it
/// blocks.
#[cfg(target_arch = "riscv32")]
pub fn dsn_net_request(head: &[u8], body: &[u8], response: &mut [u8]) -> i32 {
    signed(|| dessen::dsn_net_request(head, body, response))
}

/// `call`, XPUI's network sign in the bar while it runs, and down once it
/// returns, whatever it answers. Out of line: one copy for every call that
/// blocks.
#[cfg(any(target_arch = "riscv32", test))]
#[inline(never)]
fn signed(call: impl FnOnce() -> i32) -> i32 {
    // The sign's refresh takes the frame the screen owes along; else (a
    // popup up, no bar) it reaches the panel here, before the call blocks.
    xpui::host::set_network_activity(true);
    crate::flush();
    let answer = call();
    xpui::host::set_network_activity(false);
    answer
}

pub use dessen::{
    DSN_AES_DECRYPT, DSN_AES_ENCRYPT, DSN_AES_NOPAD, DSN_API_VERSION, DSN_BOOK_PATH_MAX,
    DSN_ERR_CANCELLED, DSN_ERR_DENIED, DSN_ERR_FORMAT, DSN_ERR_INVALID, DSN_ERR_IO,
    DSN_ERR_TOO_BIG, DSN_ERR_UNAVAILABLE, DSN_HASH_SHA1, DSN_HASH_SHA256, DSN_HOME_FILES,
    DSN_HOME_LIBRARY, DSN_HOME_OPDS, DSN_HOME_PLUGINS, DSN_HOME_SETTINGS, DSN_HOME_TRANSFER,
    DSN_PWR_BATTERY, DSN_PWR_CHARGING, DSN_PWR_EXTERNAL, DSN_PWR_FULL, DSN_PWR_UNKNOWN,
    DSN_RSA_PKCS1, DSN_RSA_RAW, DSN_SHELF_PAGE_MAX, DSN_SHELF_RECORD_MAX, DSN_SIGN_NODIGESTINFO,
};

#[cfg(test)]
mod tests;
