# Changelog

## Unreleased

- **Clipboard parity**: the stash now goes through the platform layer, so it
  works on X11 (xclip) as well as Wayland (wl-clipboard); a search field
  narrows what you copied, Clear all empties the list, and newest lands on
  top. Night light reads and writes the real GNOME key
  (`org.gnome.settings-daemon.plugins.color night-light-enabled`).

## 0.7.4 — 2027-01-01

Parity pass over the whole upstream 0.7.x UI surface:

- **Bar**: left telemetry islands (CPU sparkline, memory ring with human GB,
  network, clock), centre media pill, right app row + free disk + night light;
  palette derived from the wallpaper's dominant colour with a `#60cdff` fallback.
- **Quick settings** (Win+A / `--quick`): Wi-Fi / Bluetooth / sound / power tiles
  with live state, brightness and volume sliders, small-tile grid (Quiet, Focus,
  Theme, Screenshot, Colour picker, Night light, Cast, Accessibility), and the
  battery / lock / power row.
- **Start** (Super / `--start`): search over apps and the web, pinned grid,
  recent apps, all-apps tiles, avatar row with settings, night light, home,
  quick and power.
- **Home panel** (`--panel` / `--clip`, Win+V): greeting + clock, MPRIS player
  row with seek bar and times, timer chips, Stash / To do / Notifications tabs
  with a live to-do count, month calendar and today's events (add and delete).
- **Settings window**: every upstream option section (quick tiles, clock, pill,
  Start, alerts, clipboard, home, tools, switcher) in 40 languages.
- Panels are plain windows with their own main loop: GApplication parsed argv
  and refused `--quick` / `--start` / `--clip` while the bar was running.
- Warning-free release build; unused `smooth-motion` dependency removed.
- CLI: `--check`, `--version`, `--clip`, `--settings`, `--quick`, `--start`, bar.

## 0.7.3

- CPU / memory / disk / network islands, bar sheet container, autostart entry,
  full parity matrix (`docs/FEATURES.md`).

## 0.7.2

- First working Linux bar: layer-shell floating glass bar, clipboard stash via
  `wl-paste` polling, Super+V hotkey registration on GNOME.

## 0.7.1

- Port baseline from upstream fursonek/smooth 0.7.1: workspace crates (core,
  shapes, motion) reused unmodified.