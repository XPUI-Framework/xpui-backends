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
    dsn_fs_folder, dsn_fs_list, dsn_fs_read, dsn_fs_read_at, dsn_fs_write, dsn_haptic, dsn_hash,
    dsn_keystore, dsn_locale, dsn_open_app, dsn_open_book, dsn_open_browser, dsn_open_home,
    dsn_open_settings, dsn_pkcs12_parse, dsn_random, dsn_random_bytes, dsn_recent_shelf,
    dsn_recents, dsn_rsa_decrypt, dsn_rsa_encrypt, dsn_rsa_keygen, dsn_rsa_sign, dsn_text_input,
    dsn_text_input_with, dsn_time,
};

/// dessen's `dsn_wifi_connect`, XPUI's network sign in the bar while it
/// blocks.
#[cfg(target_arch = "riscv32")]
pub fn dsn_wifi_connect() -> i32 {
    signed(dessen::dsn_wifi_connect)
}

/// dessen's `dsn_fetch_to_sd`, XPUI's network sign in the bar while it
/// blocks.
///
/// The board draws nothing while it runs, and nothing of the app runs: put
/// up a [`Popup`](xpui::Popup) with [`show`](xpui::Popup::show) first. Back,
/// Home and sleep stop it: [`DSN_ERR_CANCELLED`], no file kept. For a long
/// transfer with a bar and a Cancel, [`dsn_download_start`].
#[cfg(target_arch = "riscv32")]
pub fn dsn_fetch_to_sd(url: &[u8], dest: &[u8]) -> i32 {
    signed(|| dessen::dsn_fetch_to_sd(url, dest))
}

/// dessen's `dsn_http_request_to_sd`, XPUI's network sign in the bar while
/// it blocks: [`dsn_fetch_to_sd`] for a request of the app's own, with its
/// headers.
///
/// `request` is [`dsn_net_request`]'s request text, a GET or a POST with its
/// `body`. A server's 401 or 403 is [`DSN_ERR_DENIED`]; what the board
/// draws (nothing) and its Back are [`dsn_fetch_to_sd`]'s.
#[cfg(target_arch = "riscv32")]
pub fn dsn_http_request_to_sd(request: &[u8], body: &[u8], dest: &[u8]) -> i32 {
    signed(|| dessen::dsn_http_request_to_sd(request, body, dest))
}

/// dessen's `dsn_net_request`, XPUI's network sign in the bar while it
/// blocks.
#[cfg(target_arch = "riscv32")]
pub fn dsn_net_request(head: &[u8], body: &[u8], response: &mut [u8]) -> i32 {
    signed(|| dessen::dsn_net_request(head, body, response))
}

/// dessen's `dsn_http_response_head`: the status and headers of the last
/// [`dsn_http_request_to_sd`], kept by the board; after a
/// [`dsn_net_request`] or a [`dsn_fetch_to_sd`], which keep none,
/// `DSN_ERR_UNAVAILABLE`. No sign: it reads what the board kept and never
/// blocks, and the sign's every change asks XPUI for a paint.
#[cfg(target_arch = "riscv32")]
pub use dessen::dsn_http_response_head;

/// dessen's `dsn_download_start`: [`dsn_http_request_to_sd`]'s download,
/// run while the app runs on, XPUI's network sign in the bar from the
/// moment it starts.
///
/// 0 once the board has it; `DSN_EV_DOWNLOAD` events then reach the
/// screen's `tick` as it moves and when it ends, where
/// [`dsn_download_status`] reads it. One runs at a time, and while it does
/// every other call that waits on the device answers [`DSN_ERR_BUSY`].
/// The app ending, or opening a book, stops it.
#[cfg(target_arch = "riscv32")]
pub fn dsn_download_start(request: &[u8], body: &[u8], dest: &[u8]) -> i32 {
    begun(dessen::dsn_download_start(request, body, dest))
}

/// dessen's `dsn_download_status`: how far the background download is.
///
/// `progress` gets `{u32 received, u32 total}`, little-endian, `total` 0
/// when the server gave no size. [`DSN_PENDING`] while it runs, then its
/// end: the bytes saved or a `DSN_ERR_*`. Reading the end takes XPUI's
/// network sign down.
#[cfg(target_arch = "riscv32")]
pub fn dsn_download_status(progress: &mut [u8]) -> i32 {
    settled(dessen::dsn_download_status(progress))
}

/// dessen's `dsn_download_cancel`: stops the download, keeping no file, and
/// answers its end as [`dsn_download_status`] does. XPUI's network sign
/// goes down.
#[cfg(target_arch = "riscv32")]
pub fn dsn_download_cancel() -> i32 {
    settled(dessen::dsn_download_cancel())
}

/// `call`, XPUI's network sign in the bar while it runs. Out of line: one
/// copy for every call that blocks. A call refused because a background
/// download runs leaves the sign up, as that download still has it.
#[cfg(any(target_arch = "riscv32", test))]
#[inline(never)]
fn signed(call: impl FnOnce() -> i32) -> i32 {
    xpui::host::set_network_activity(true);
    let answer = call();
    xpui::host::set_network_activity(answer == DSN_ERR_BUSY);
    answer
}

/// A background download's start: the sign goes up once the board has it.
#[cfg(any(target_arch = "riscv32", test))]
fn begun(answer: i32) -> i32 {
    if answer == 0 {
        xpui::host::set_network_activity(true);
    }
    answer
}

/// A background download's status or stop: the sign goes down at its end.
#[cfg(any(target_arch = "riscv32", test))]
fn settled(answer: i32) -> i32 {
    if answer != DSN_PENDING {
        xpui::host::set_network_activity(false);
    }
    answer
}

pub use dessen::{
    DSN_AES_DECRYPT, DSN_AES_ENCRYPT, DSN_AES_NOPAD, DSN_API_VERSION, DSN_BOOK_PATH_MAX,
    DSN_ERR_BUSY, DSN_ERR_CANCELLED, DSN_ERR_DENIED, DSN_ERR_FORMAT, DSN_ERR_INVALID, DSN_ERR_IO,
    DSN_ERR_NO_MEMORY, DSN_ERR_TOO_BIG, DSN_ERR_UNAVAILABLE, DSN_FOLDER_CACHE, DSN_FOLDER_CONFIG,
    DSN_HASH_SHA1, DSN_HASH_SHA256, DSN_HOME_FILES, DSN_HOME_LIBRARY, DSN_HOME_OPDS,
    DSN_HOME_PLUGINS, DSN_HOME_SETTINGS, DSN_HOME_TRANSFER, DSN_IMAGE_BOX_MAX, DSN_PENDING,
    DSN_PWR_BATTERY, DSN_PWR_CHARGING, DSN_PWR_EXTERNAL, DSN_PWR_FULL, DSN_PWR_UNKNOWN,
    DSN_RESPONSE_HEAD_MAX, DSN_RSA_PKCS1, DSN_RSA_RAW, DSN_SHELF_PAGE_MAX, DSN_SHELF_RECORD_MAX,
    DSN_SIGN_NODIGESTINFO,
};

#[cfg(test)]
mod tests;
