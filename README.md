# Smooth for Linux

A Linux port of [Smooth](https://github.com/fursonek/smooth) — the Windows 11 shell
with a floating bar of glass islands and one pill that grows into whatever you need.

**Status: work in progress.** The configuration, layout, theme and motion engine run
on Linux unmodified; the Linux platform layer and the GTK 4 shell are being built up.
See [docs/FEATURES.md](docs/FEATURES.md) for the full feature map and
[docs/PORTING.md](docs/PORTING.md) for how the port is put together.

## What this is

Smooth replaces the Windows 11 taskbar, Start menu, Alt+Tab and quick settings with a
floating bar of translucent islands and a pill that expands into a home panel: player,
search, calculator, weather, calendar and notifications.

This repository brings the same shell — the same `config.toml`, the same look and the
same abilities — to Linux. Built and tested against Zorin OS 18 / Ubuntu 24.04
(GNOME on Wayland and X11); should work on any GTK 4 desktop.

## Credits and licence

- **Original author:** fursonek and the Smooth contributors — <https://github.com/fursonek/smooth>
- **Licence:** GPL-3.0-only, as upstream. This port is a derivative work and keeps that
  licence. See [LICENSE](LICENSE) and [NOTICE.md](NOTICE.md).
- **Linux port:** mrblack07, produced with the assistance of the **Muse-Glimmer**
  large language model (Muse-Glimmer-1.5-30B) running under the
  [Hermes Agent](https://hermes-agent.nousresearch.com/docs) — see
  [NOTICE.md](NOTICE.md) for the porting method.

The crates `smooth-motion`, `smooth-shapes` and `smooth-core` are copied verbatim from
upstream at version 0.7.1; all Linux-specific code is new and lives in `crates/linux`.

## Repository layout

| Crate | Role | Origin |
|---|---|---|
| `crates/motion` | Interruptible springs and motion tokens | upstream, unmodified |
| `crates/shapes` | Colours, wallpaper-derived palettes, rectangles | upstream, unmodified |
| `crates/core` | Configuration, layout and logic, free of OS code | upstream, unmodified |
| `crates/linux` | Linux platform layer + GTK 4 shell (in progress) | new for this port |

## Building

```sh
# 1. Get the code
git clone https://github.com/MrBlacko7/smooth-linux.git
cd smooth-linux

# 2. GTK 4 development files (Debian/Ubuntu/Zorin)
sudo apt install libgtk-4-dev

# 3. Build and smoke-test — run these from the repo root
#    (the directory containing Cargo.toml)
cargo build --release          # or: cargo build --profile fast
./target/release/smooth --check
```

If `cargo build` says "could not find `Cargo.toml`", you are not in the repo
directory — `cd` into the folder you cloned.

### Installing as a package

```sh
./packaging/build-deb.sh                 # after cargo build --release
sudo apt install ./smooth_*_amd64.deb   # installs /usr/bin/smooth
```

To start the bar at login, copy the desktop entry into your autostart folder:

```sh
mkdir -p ~/.config/autostart && cp packaging/smooth.desktop ~/.config/autostart/
```

Optional runtime helpers the shell uses when present: `playerctl` (media keys),
`wl-clipboard`/`xclip` (clipboard), `brightnessctl`, `pactl`.

## Configuration

The port reads the **same** `config.toml` as the Windows version:

```sh
mkdir -p ~/.config/smooth
# copy an existing config, or let the shell write defaults on first run
```

Because `smooth-core` is reused unmodified, every setting (bar edge, islands, pill
contents, weather town, search, calculator, language) means exactly what it means on
Windows.

## Status summary

- **Done:** config/theme/layout/motion engine (upstream code), Linux platform layer
  (gsettings, clipboard, app list/launch, disk, network, wallpaper), Open-Meteo
  weather + geocoding client, GTK CSS theme generator (wallpaper accent → glass palette),
  first visible bar — glass islands with app menu, live clock and weather, right-click
  to quit; docks edge-full-width on wlroots compositors (Sway, Wayfire, Hyprland),
  `.deb` packaging (`packaging/build-deb.sh`)
- **In progress:** pill, home panel; docking on GNOME — mutter ignores the layer-shell
  protocol, so there the bar shows as a floating window until a GNOME-side solution lands
- **Planned:** autostart, global shortcuts, per-monitor placement

Not affiliated with or endorsed by the upstream Smooth project.