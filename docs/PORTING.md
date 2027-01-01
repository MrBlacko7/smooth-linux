# Porting notes: Smooth (Windows 11) → Linux

How this port is put together, what was reused, what was rewritten, and the API
pitfalls found along the way.

## The upstream problem

Upstream Smooth (v0.7.1) is ~62,000 lines of Rust across six crates. Measured:

| Crate | Lines | OS coupling |
|---|---|---|
| `smooth-motion` | ~1,500 | none — springs and motion tokens |
| `smooth-shapes` | ~2,500 | none — colours, palettes, rectangles |
| `smooth-core` | ~12,600 | none — config, layout, calc, search, i18n, dates |
| `smooth-platform` | ~15,000 | Win32/WinRT throughout |
| `smooth-compose` | ~10,000 | Windows compositor (DWM) throughout |
| `smooth-shell` | ~20,500 | Win32 throughout |

There is exactly **one** `cfg` gate in the whole tree and zero
`cfg(target_os = "linux")` code, so nothing could be conditionally compiled; the
Win32 crates had to be reimplemented, not patched. The `windows = "=0.62.2"`
dependency pins the whole platform/compose/shell stack to Windows.

## What was reused

`smooth-motion`, `smooth-shapes` and `smooth-core` are copied **verbatim** into
`crates/` and compile on Linux as-is (verified with `cargo check`). Consequences:

- The `Config` struct is a plain serde tree, so the **same `config.toml`** works:
  bar edge/order, islands, pill contents, quick settings, weather town, search,
  calculator, 40 bundled languages, calendar conversions.
- `shapes::color::accent()` (wallpaper → palette) and `Palette::new()` are pure math
  and feed the GTK CSS generator directly.
- `core::calc`, `core::search` (folding + ranking), `core::feeds` (town list),
  `core::stash`/`store` are reused logic.

## What was rewritten: `crates/linux`

One new crate replaces platform + compose + shell, module by module:

| Module | Replaces | Linux mechanism |
|---|---|---|
| `sys.rs` | `smooth-platform` | gsettings (GNOME), `wl-copy`/`wl-paste`/`xclip` (clipboard), gio `AppInfo` (app list + launch), `statfs` (disks), `/proc` + `/sys` (CPU/memory/network), gsettings keyword (wallpaper) |
| `web.rs` | `shell/jobs.rs` weather | Open-Meteo forecast + geocoding (same service and town semantics as upstream) |
| `css.rs` | `smooth-compose` glass | `Palette`/`Look` → GTK 4 CSS sheet: glass tint, rims, hover states, full-glass vs solid |
| `main.rs` | `smooth-shell` entry | GTK 4 application (shell UI in progress; `--check` boots the platform layer) |

## Compositor approach

Windows gets glass from DWM for free. On Linux the plan is:

- **Wayland (GNOME/Zorin default):** layer-shell surfaces via `gtk4-layer-shell`
  (or an always-on-top, skip-taskbar, undecorated GTK window as fallback) with CSS
  `opacity`/blur approximating the glass islands.
- **X11:** undecorated override-redirect windows with a compositing manager for
  translucency.

True backdrop-blur sampling of the wallpaper is not available on GNOME Wayland the
way DWM does it; the CSS generator tints from the wallpaper accent palette instead
(the same `accent()` pipeline upstream uses for its own theming).

## gtk4-rs / crate API pitfalls found while porting

Verified against gtk4-rs 0.9 / gio 0.20 / ureq 2 on Ubuntu 24.04:

- `gio::AppInfo` instance methods (`id`, `name`, `launch`, `icon`) live on the
  **`AppInfoExt`** trait — import `gtk::gio::prelude::AppInfoExt` or they won't resolve.
- `AppInfo::name()` returns `GString` (not `Option`); `id()` returns `Option<GString>`.
- `AppInfo::launch` signature is `launch(&self, files: &[File], context:
  Option<&impl IsA<AppLaunchContext>>) -> Result<(), glib::Error>` — pass
  `None::<&gtk::gio::AppLaunchContext>` when no context.
- ureq 2 has `into_string()` / `into_json()`, **not** `into_body()`.
- `libc::statfs` needs a `CString` path — `Path` has no `as_ptr()`.
- `shapes::color::rgb(hex)` is a **free function**, not `Color::rgb`.
- GTK 4.14.5 is the version in Ubuntu 24.04 / Zorin OS 18; `libgtk-4-dev` is the
  build dependency.

## Packaging plan (`.deb`)

Not yet wired; intended layout:

- `cargo build --release`, install `target/release/smooth` to `/usr/bin/smooth`
- `DEBIAN/control`: `Depends: libgtk-4-1, ...`, recommends `playerctl`,
  `wl-clipboard`, `brightnessctl`
- desktop file + autostart entry for the session
- built with `dpkg-deb --build` (or `cargo-deb`), targeting Ubuntu 24.04 noble /
  Zorin OS 18

## Verification status

- `cargo build --profile release` green, zero warnings (rustc 1.90+, GTK 4.14.5).
- `smooth --check` boots config + palette + platform layer.
- Bar, quick settings, Start and the home panel all render and run live on
  Zorin/GNOME Wayland (verified by screenshot, 2027-01-01).

## Live notes (2027-01-01, Zorin/GNOME Wayland, mutter)

- mutter implements no `zwlr_layer_shell` at all: the bar logs "Failed to
  initialize layer surface" and renders as a plain window floating mid-screen.
  gtk4-rs 0.11 exposes no window-position API, so an XWayland bottom-dock
  fallback is not possible either; docking stays compositor-bound.
- The Session Lock protocol is unsupported; the lock action uses
  `loginctl lock-session` instead.
- Screenshots: `grim`/`scrot` fail (no `wlr-screencopy` on mutter);
  `gnome-screenshot -f` works and was used to verify every panel.
- Panels (`--settings`, `--quick`, `--start`, `--panel`, `--clip`) run as
  plain `gtk::Window`s with their own `MainLoop`: GApplication parses argv and
  refuses unknown options while another instance holds the application id.
- `sudo` needs a password on this machine (`sudo -n` fails); `setsid` needs
  `--fork` from a non-interactive shell.