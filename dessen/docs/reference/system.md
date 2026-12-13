# The device, and nothing else

What an app takes from dessen: its heap and its stack, its entry point, and the
device's system calls. An app declares `xpui` and `xpui-dessen`, and no
`dessen` of its own, so the screen is XPUI's alone: dessen's drawing, clipping,
refresh and events are not an app's to call.

## Topics

| | |
|---|---|
| [`heap!`](#xpui_dessenheap) | Sets aside the app's heap, `$size` bytes, for everything `alloc` takes. |
| [`stack!`](#xpui_dessenstack) | Sets the app's stack, `$bytes` bytes, in the image header the firmware reads. |
| [`system`](#xpui_dessensystem) | What an app may ask of the device beyond the screen. |

## `xpui_dessen::heap!`

Sets aside the app's heap, `$size` bytes, for everything `alloc` takes.

```text
macro_rules! heap
```

```text
xpui_dessen::heap!(2048);
```

dessen's own `heap!`, through this crate.

## `xpui_dessen::stack!`

Sets the app's stack, `$bytes` bytes, in the image header the firmware reads.

```text
macro_rules! stack
```

```text
xpui_dessen::stack!(2560);
```

dessen's own `stack!`, through this crate. It exists on the VM only.

## `xpui_dessen::system`

What an app may ask of the device beyond the screen.

```text
pub mod system
```

Storage, the network, the clock, randomness, opening the system's own screens,
and the firmware's cryptography: dessen's calls and constants, named one by one.

| Area | Calls |
|---|---|
| Storage | `dsn_fs_read`, `dsn_fs_read_at`, `dsn_fs_write`, `dsn_fs_delete`, `dsn_fs_list`, `dsn_fs_app_dir`, `dsn_fs_folder` (`DSN_FOLDER_CONFIG`, `DSN_FOLDER_CACHE`) |
| Network | `dsn_wifi_connect`, `dsn_net_request`, `dsn_fetch_to_sd`, `dsn_http_request_to_sd`, `dsn_http_response_head`, `dsn_download_start`, `dsn_download_status`, `dsn_download_cancel` |
| Time | `dsn_clock`, `dsn_time` |
| Device | `dsn_device`, `dsn_device_id`, `dsn_battery`, `dsn_backlight`, `dsn_backlight_get`, `dsn_haptic`, `dsn_accel`, `dsn_locale` |
| Randomness | `dsn_random`, `dsn_random_bytes` |
| The system's screens | `dsn_open_home`, `dsn_open_app`, `dsn_open_book`, `dsn_open_browser`, `dsn_open_settings`, `dsn_text_input`, `dsn_text_input_with` |
| Books | `dsn_recents`, `dsn_recent_shelf`, `dsn_book_cover`, `dsn_book_progress` |
| Cryptography | `dsn_hash`, `dsn_aes_cbc`, `dsn_rsa_keygen`, `dsn_rsa_encrypt`, `dsn_rsa_decrypt`, `dsn_rsa_sign`, `dsn_pkcs12_parse`, `dsn_keystore` |

With them come their constants: `DSN_HOME_*`, `DSN_ERR_*`, `DSN_PWR_*`,
`DSN_HASH_*`, `DSN_AES_*`, `DSN_RSA_*`, `DSN_SIGN_NODIGESTINFO`,
`DSN_BOOK_PATH_MAX`, `DSN_SHELF_*`, `DSN_RESPONSE_HEAD_MAX` and
`DSN_API_VERSION`. The calls exist on
the VM only.

`dsn_text_input(prompt, out)` opens the board's keyboard empty;
`dsn_text_input_with(prompt, initial, out)` opens it on `initial`, cut to
`out`'s length, for an editor that changes a saved value. Both answer the
length typed, or a negative code when the reader cancels.

`dsn_device` fills dessen's `dsn_device_info` into the bytes it is handed.
Byte 21, `has_psram`, is 1 on a board with PSRAM: an app that runs everywhere
reads it to switch PSRAM-only features on. An app that cannot run without
PSRAM says `"requires": ["psram"]` in its manifest instead, and is not
started on a board without it.

```text
let mut info = [0u8; 24];
let has_psram = xpui_dessen::system::dsn_device(&mut info) >= 22 && info[21] != 0;
```

The list is kept by hand: a call dessen adds is not an app's until it is named
here, so it needs an `xpui-backends` release first.

The network's calls are dessen's, said to XPUI: the bar shows XPUI's network
sign (`xpui::host::set_network_activity`) while `dsn_wifi_connect`,
`dsn_net_request`, `dsn_fetch_to_sd` or `dsn_http_request_to_sd` blocks.
Each answers what dessen's does. The board draws nothing while one runs,
and nothing of the app runs either, so a screen puts up its own popup
first (`Popup::show`); Back, Home and sleep stop a download with
`DSN_ERR_CANCELLED` and no file kept.
`dsn_http_request_to_sd` is `dsn_fetch_to_sd` for a request of the app's
own, `dsn_net_request`'s text with its headers; a server's 401 or 403 is
`DSN_ERR_DENIED`. `dsn_http_response_head` reads the status and headers
the board kept from the last `dsn_http_request_to_sd`
(`DSN_ERR_UNAVAILABLE` after a `dsn_net_request` or a `dsn_fetch_to_sd`,
which keep none), and shows no sign: it never blocks.

A long download, one a screen shows with a bar and a Cancel, runs in the
background: `dsn_download_start(request, body, dest)` takes
`dsn_http_request_to_sd`'s arguments and returns at once (0 once the board
has it), and the app runs on. The board's `DSN_EV_DOWNLOAD` events are no
input: each reaches the screen's `tick` in a quiet frame, where
`dsn_download_status(progress)` reads `{u32 received, u32 total}` (total 0
with no size given) and answers `DSN_PENDING` while it runs, then its end.
`dsn_download_cancel()` stops it. XPUI's network sign is up from a start
until the status reads the end or a cancel stops it. While one runs, every
other call that waits on the device answers `DSN_ERR_BUSY`, and leaves the
sign up; the app ending, or opening a book, stops it. A screen that shows
it in a `Popup` with `.cancel` lets one Back leave: it claims
`Key::Back` in `on_key`, which hears the bar's back arrow too, stops the
download and dismisses itself.

**Example — the screen's ink is not here**

```rust,compile_fail,E0425
let ink = xpui_dessen::system::DSN_BLACK;
```

**Example — nor is anything of dessen's past what the macros expand to**

```rust,compile_fail,E0425
let ink = xpui_dessen::__dessen::DSN_BLACK;
```

**Example — what is here, an app names**

```rust
assert_ne!(xpui_dessen::system::DSN_HOME_LIBRARY, xpui_dessen::system::DSN_HOME_FILES);
```
