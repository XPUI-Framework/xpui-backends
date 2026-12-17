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
| Storage | `dsn_fs_read`, `dsn_fs_read_at`, `dsn_fs_write`, `dsn_fs_delete`, `dsn_fs_list`, `dsn_fs_app_dir`, `dsn_image_convert` |
| Network | `dsn_wifi_connect`, `dsn_net_request`, `dsn_fetch_to_sd` |
| Time | `dsn_clock`, `dsn_time` |
| Device | `dsn_device`, `dsn_device_id`, `dsn_battery`, `dsn_backlight`, `dsn_backlight_get`, `dsn_haptic`, `dsn_accel`, `dsn_locale` |
| Randomness | `dsn_random`, `dsn_random_bytes` |
| The system's screens | `dsn_open_home`, `dsn_open_app`, `dsn_open_book`, `dsn_open_browser`, `dsn_open_settings`, `dsn_text_input` |
| Books | `dsn_recents`, `dsn_recent_shelf`, `dsn_book_cover`, `dsn_book_progress` |
| Cryptography | `dsn_hash`, `dsn_aes_cbc`, `dsn_rsa_keygen`, `dsn_rsa_encrypt`, `dsn_rsa_decrypt`, `dsn_rsa_sign`, `dsn_pkcs12_parse`, `dsn_keystore` |

With them come their constants: `DSN_HOME_*`, `DSN_ERR_*`, `DSN_PWR_*`,
`DSN_HASH_*`, `DSN_AES_*`, `DSN_RSA_*`, `DSN_SIGN_NODIGESTINFO`,
`DSN_BOOK_PATH_MAX`, `DSN_SHELF_*` and `DSN_API_VERSION`. The calls exist on
the VM only.

`dsn_text_input(prompt, out)` opens the board's keyboard empty, and answers
the length typed, or a negative code when the reader cancels.

`dsn_image_convert(src, dest, height)` makes the JPEG or PNG at `src` (the
board picks by its name's ending) a 1-bit BMP at `dest`, `height` pixels
tall and at least 0.6 of that wide, covering that box; it blocks a moment,
and answers `DSN_ERR_FORMAT` for a picture the board cannot read.
`library::draw_image` draws the BMP from a canvas.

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
sign (`xpui::host::set_network_activity`) while `dsn_net_request` or
`dsn_fetch_to_sd` blocks, unless a popup is up, and takes it down once it
returns, whatever it answers. `dsn_wifi_connect` shows none: it answers at
once where Wi-Fi is up. Each answers what dessen's does. The board draws
nothing while one runs, and nothing of the app runs either, so a screen puts
up its own popup first (`Popup::show`).
`dsn_fetch_to_sd(request, dest)` takes a GET in `dsn_net_request`'s request
text, `GET <url>` then a `Name: value` line for each header, so the headers
(an `Authorization`) go with it; a server's 401 or 403 is `DSN_ERR_DENIED`,
and Back and Home stop it with `DSN_ERR_CANCELLED` and no file kept.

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
