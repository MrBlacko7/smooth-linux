# Notice and attribution

Smooth for Linux is a derivative work of **Smooth** by **fursonek** and the Smooth
contributors, licensed GPL-3.0-only: <https://github.com/fursonek/smooth>

## Upstream code

The crates `smooth-motion`, `smooth-shapes` and `smooth-core` (about 16,600 lines) are
copied verbatim from upstream Smooth version 0.7.1 and are **unmodified**. Copyright in
those files remains with the upstream authors; the upstream `LICENSE` (GPL-3.0-only)
applies to the whole work, as it must for a derivative.

## Linux port code

The crate `crates/linux` — the Linux platform layer (`sys.rs`), the Open-Meteo weather
client (`web.rs`), the GTK CSS theme generator (`css.rs`) and the shell entry point —
is new code written for this port. The upstream `smooth-platform`, `smooth-compose` and
`smooth-shell` crates are written against Win32/WinRT with no OS abstraction and could
not be reused; their functionality is being reimplemented here against GTK 4, gsettings
and standard Linux tools. See [docs/PORTING.md](docs/PORTING.md).

## Porting method

This port was produced with the assistance of the **Muse-Glimmer** large language model
(Muse-Glimmer-1.5-30B) running under the **Hermes Agent**
(<https://hermes-agent.nousresearch.com/docs>). The model:

- analysed the upstream source tree (146 Rust files, ~62,000 lines) and determined
  which crates are OS-free and reusable;
- wrote the Linux platform layer, the weather client, the CSS theme generator, the
  workspace manifest and this documentation;
- verified the reused engine crates and the new crate compile on Linux.

The upstream engine code itself is unmodified upstream work, not model output.

## Disclaimer

This project is not affiliated with or endorsed by the upstream Smooth project or its
author. "Smooth" is used descriptively to identify the original work being ported.