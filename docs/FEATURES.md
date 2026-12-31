# Feature map: Windows Smooth → Linux

Status legend: ✅ done · 🚧 partial ·  planned · ⛔ needs a GNOME shell extension or a wlroots compositor

Every feature the upstream README (<https://github.com/fursonek/smooth>, v0.7.1) promises,
checked against what the Linux build actually does. "Platform" means the Linux layer exists
and works but nothing in the shell UI calls it yet.

## Bar

| Feature (upstream) | Windows mechanism | Linux mechanism | Status |
|---|---|---|---|
| Floating bar of glass islands | DWM materials | GTK 4 layer surface + `css.rs` sheet | ✅ (docks on wlroots; floats on GNOME — see below) |
| Island: date & weather | Win32 | clock label + Open-Meteo `web.rs` | ✅ |
| Island: memory | Win32 perf counters | `/proc/meminfo` | ✅ |
| Island: processor | Win32 perf counters | `/proc/stat`, 2 s sample | ✅ |
| Island: disk | Win32 | `statvfs` | ✅ |
| Island: network | Win32 | `/proc/net/dev` rates | ✅ |
| Island: apps | Win32 | gio `AppInfo` list in menu popover | 🚧 menu list only, no pinned row |
| Island: AI plan limits | local files/URLs | — | 📋 core reader portable; no UI |
| Island: GitHub activity | GitHub API | ureq available | 📋 |
| Island: screen time | Win32 | — | 📋 |
| Island: wallpaper | Win32 | wallpaper → accent palette | ✅ as accent source |
| Island: tray icons | Win32 tray | StatusNotifier via DBus | 📋 |
| Island: show-desktop button | Win32 | no Wayland API on mutter | ⛔ |
| Drag islands / apps to reorder | Win32 | GTK drag source/target | 📋 |
| Icons grow under the pointer | Win32 | GTK hover CSS | 📋 |
| Live window previews, drag to move | Win32 | no mutter API | ⛔ |
| Busy-program amber | Win32 | `urgent` hint via portal | 📋 |
| Appears on every screen / top or bottom / centred | Win32 monitor API | GDK monitors; edge from config | 🚧 edge yes, per-monitor no |
| Auto-hide + touch-edge reveal | Win32 | layer-shell exclusive zone | 🚧 docked compositors only |
| Touch styles (give/hop, calm, 3 speeds) | Win32 springs | `smooth-motion` crate reused; not wired | 📋 |
| Hover a player: play/pause/skip | Windows media sessions | MPRIS via `playerctl` (platform layer) | 🚧 |

## Pill and home panel

| Feature (upstream) | Windows mechanism | Linux mechanism | Status |
|---|---|---|---|
| Pill: music with live sound wave | WASAPI | playerctl + pactl meter | 📋 |
| Pill: running timer | Win32 | `smooth-core` timer logic reused | 📋 |
| Pill: next event / notification / volume / mic-cam / login code | Win32 | portal + gsettings (platform) | 📋 |
| Click → home panel | Win32 | GTK window | 📋 |
| Player with seeking, focus mode | Win32 | playerctl (platform) | 🚧 platform |
| Stash: clipboard history + file drops, drag out | Win32 clipboard chain | `wl-paste`/`wl-copy` (platform) | 🚧 platform |
| To-do list | Win32 | `smooth-core` store reused | 📋 |
| Notifications list | Win32 | portal / gsettings | 📋 |
| Calendar + "dentist at 3 pm tomorrow" | Win32 | `core::calendars` + natural language reused | 📋 |

## Clipboard, screenshots, Start, Alt+Tab

| Feature (upstream) | Windows mechanism | Linux mechanism | Status |
|---|---|---|---|
| Win+V clipboard list (texts, links, colours, files, pictures) | Win32 clipboard | platform layer done; UI missing | 🚧 |
| Search, pin, picture filter in clipboard | Win32 | `core::search` reused | 📋 |
| Screenshot flies into pill, markup, history | Win32 | `gnome-screenshot`/portal + image crate | 📋 |
| Start & search (Win key): apps, Steam, settings, files, sums, meanings, web | Win32 | `core::search` + gio apps reused | 🚧 search core only |
| Right-click app: pin, run as admin, file location, uninstall | Win32 | gio AppInfo + portal | 📋 |
| Alt+Tab live windows, filter, number jump, Delete close | Win32 | no mutter API | ⛔ |
| Middle click app: new window / close all | Win32 | gio launch with flags | 📋 |

## Quick settings, limits, agents, safety

| Feature (upstream) | Windows mechanism | Linux mechanism | Status |
|---|---|---|---|
| Wi-Fi, Bluetooth tiles | WinRT | `nmcli` / `bluetoothctl` | 📋 |
| Sound output, per-app volume | Win32 audio | `pactl` (platform) | 🚧 platform |
| Brightness incl. external monitors | Win32 | `brightnessctl` / `/sys/class/backlight` | 📋 |
| Power mode, colour picker, night light | WinRT | gsettings (platform) | 📋 |
| Tray icon pinning / group drag | Win32 tray | StatusNotifier | 📋 |
| AI plan limits rings + detail | local files/URLs | `core` reader portable | 📋 |
| Agent threads notifications (opt-in) | T3 Code files | file watch | 📋 |
| Floating panels toggle | Win32 | — | 📋 |
| Show-desktop corner button | Win32 | ⛔ on mutter | ⛔ |
| Taskbar safety: state written down, watchdog, `--restore` | Win32 taskbar | hides nothing yet; watchdog portable | 📋 |
| In-pill updates, opt-out | Win32 updater | GitHub releases via ureq | 📋 |
| CLI: `--try`, `--install`, `--quit`, `--uninstall`, `--restore` | Win32 installer | `--check`, `--version`, bar; deb package | 🚧 |

## Look, input, languages

| Feature (upstream) | Windows mechanism | Linux mechanism | Status |
|---|---|---|---|
| Colours follow the wallpaper | shapes::accent | reused + `css.rs` | ✅ |
| Dark and light theme | Win32 | gsettings color-scheme (`sys::is_dark`) | ✅ |
| Keyboard control everywhere | Win32 | GTK focus + global hotkeys via GNOME custom keybindings | 📋 |
| Screen-reader names/values | Win32 UIA | ATK (GTK built in) | 📋 |
| No movement when animations off | Win32 | gsettings prefer-reduced-motion | 📋 |
| 16 languages | `core::i18n` | reused unmodified (40 languages) | ✅ core, UI strings unwired |

## The mutter limitation, plainly

GNOME's mutter does not implement the `wlr-layer-shell` protocol, so on GNOME the bar is a
plain undecorated window: it floats (currently centred) instead of docking edge-full-width,
and reserves no screen space. On wlroots compositors (Sway, Wayfire, Hyprland) the same
binary docks properly via layer-shell. A GNOME-side dock (shell extension) is the open item.
Global hotkeys (Win+V, Alt+Tab replacement…) would need the same shell side or GNOME custom
keybindings per action.

Feature descriptions in the first column follow the upstream README; this map is the port's
working checklist and is re-checked against the upstream repo at every release pass.