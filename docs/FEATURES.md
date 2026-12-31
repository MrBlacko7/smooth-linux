# Feature map: Windows Smooth → Linux

Status legend: ✅ done · 🚧 in progress · 📋 planned

| Feature (upstream) | Windows mechanism | Linux mechanism | Status |
|---|---|---|---|
| Config file (`config.toml`) | `smooth-core` | reused unmodified | ✅ |
| 40-language i18n | `smooth-core` | reused unmodified | ✅ |
| Calculator | `core::calc` | reused unmodified | ✅ |
| App search (fold + rank) | `core::search` | reused unmodified | ✅ |
| Calendar conversions (incl. non-Gregorian) | `core::calendars` | reused unmodified | ✅ |
| Weather (Open-Meteo) + town picker | `shell/jobs.rs` | `web.rs` (same API) | ✅ |
| Wallpaper → accent palette | `shapes::accent()` | reused + `css.rs` | ✅ |
| GTK CSS theme (glass tint, rims, states) | DWM materials | `css.rs` generator | ✅ |
| Media session controls | Windows media sessions | MPRIS via `playerctl` | ✅ (platform layer) |
| Clipboard | Win32 clipboard | `wl-copy`/`wl-paste`/`xclip` | ✅ |
| App list + launch | Shell associations | gio `AppInfo` | ✅ |
| Disk / memory / CPU / network stats | Win32 APIs | `statfs`, `/proc`, `/sys` | ✅ |
| System settings read/write | Registry/WinRT | `gsettings` | ✅ |
| Bar with glass islands | DWM + Win32 | GTK 4 layer surface + CSS | 🚧 |
| Pill (wave, timer, events, notifications) | DWM + Win32 | GTK 4 + portal/gsettings | 🚧 |
| Home panel (player, seek, volume) | Win32 | GTK 4 + `playerctl`/`pactl` | 🚧 |
| Drag/reorder islands | Win32 | GTK drag | 🚧 |
| Bar position, per-monitor | Win32 monitor API | GDK monitors/workareas | 📋 |
| Auto-hide + touch edge reveal | Win32 | compositor-dependent | 📋 |
| Touch response styles (give/hop, calm) | Win32 | GTK gestures | 📋 |
| Live window previews, busy-program amber | Win32 | portal/compositor | 📋 |
| Mic/camera in-use indicator | Win32 | portal / pulse | 📋 |
| `.deb` package | (Windows installer) | `dpkg-deb` | 📋 |

Feature descriptions in the first column follow the upstream README
(<https://github.com/fursonek/smooth>); this map is the port's working checklist.