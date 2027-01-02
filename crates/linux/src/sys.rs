//! Everything the port asks of Linux, one function per feature — the counterpart of the repository's
//! `smooth-platform` crate, which is written against Win32 and cannot be reused here.
//!
//! Where Windows has an API (taskbar, DWM, tray), Linux has a file, a command or a setting; this module
//! is the single place that knows about them.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use gtk::gio::prelude::AppInfoExt;

// ---------------------------------------------------------------- gsettings

pub fn gsettings_get(schema: &str, key: &str) -> Option<String> {
    let out = Command::new("gsettings").args(["get", schema, key]).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

pub fn gsettings_set(schema: &str, key: &str, value: &str) -> bool {
    Command::new("gsettings")
        .args(["set", schema, key, value])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn unquote_percent(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v as char);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

/// The current desktop wallpaper, if GNOME says where it is.
pub fn wallpaper_path() -> Option<PathBuf> {
    let uri = gsettings_get("org.gnome.desktop.background", "picture-uri")?;
    let uri = uri.trim_matches('\'');
    let path = uri.strip_prefix("file://")?;
    let p = PathBuf::from(unquote_percent(path));
    p.exists().then_some(p)
}

pub fn is_dark() -> bool {
    matches!(
        gsettings_get("org.gnome.desktop.interface", "color-scheme").as_deref(),
        Some("prefer-dark")
    )
}

pub fn set_dark(dark: bool) {
    gsettings_set(
        "org.gnome.desktop.interface",
        "color-scheme",
        if dark { "prefer-dark" } else { "default" },
    );
}

pub fn night_light() -> bool {
    gsettings_get("org.gnome.settings-daemon.plugins.color", "night-light-enabled")
        .as_deref()
        == Some("true")
}

pub fn set_night_light(on: bool) {
    gsettings_set(
        "org.gnome.settings-daemon.plugins.color",
        "night-light-enabled",
        if on { "true" } else { "false" },
    );
}

/// The GNOME shell's own pinned apps, used when Smooth's config pins nothing.
pub fn favorite_apps() -> Vec<String> {
    let raw = gsettings_get("org.gnome.shell", "favorite-apps").unwrap_or_default();
    raw.trim_matches(|c| c == '[' || c == ']')
        .split(',')
        .map(|s| s.trim().trim_matches('\'').to_string())
        .filter(|s| s.ends_with(".desktop"))
        .collect()
}

// ---------------------------------------------------------------- memory

fn parse_kb(s: &str) -> u64 {
    s.split_whitespace()
        .next()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
}

/// (used kB, total kB)
pub fn mem_used_total() -> Option<(u64, u64)> {
    let s = fs::read_to_string("/proc/meminfo").ok()?;
    let mut total = 0;
    let mut avail = 0;
    for line in s.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total = parse_kb(rest);
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            avail = parse_kb(rest);
        }
    }
    (total > 0).then(|| (total.saturating_sub(avail), total))
}

/// Pretty-print a byte count the way the bar shows it: `12.4 GB`, `512 MB`.
pub fn bytes_human(b: u64) -> String {
    const GB: u64 = 1_000_000_000;
    const MB: u64 = 1_000_000;
    const KB: u64 = 1_000;
    if b >= GB {
        format!("{:.1} GB", b as f64 / GB as f64)
    } else if b >= MB {
        format!("{} MB", b / MB)
    } else if b >= KB {
        format!("{} kB", b / KB)
    } else {
        format!("{b} B")
    }
}

// ---------------------------------------------------------------- cpu

/// (idle, total) jiffies from the first `cpu` line of /proc/stat.
pub fn cpu_sample() -> Option<(u64, u64)> {
    let line = fs::read_to_string("/proc/stat").ok()?.lines().next()?.to_string();
    let f: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .filter_map(|v| v.parse().ok())
        .collect();
    if f.len() < 5 {
        return None;
    }
    let idle = f[3] + f[4]; // idle + iowait
    let total: u64 = f.iter().sum();
    Some((idle, total))
}

/// Percentage busy since the previous sample, and the new sample.
pub fn cpu_percent(prev: Option<(u64, u64)>) -> (Option<f32>, (u64, u64)) {
    let Some(cur) = cpu_sample() else {
        return (None, prev.unwrap_or((0, 0)));
    };
    let out = match prev {
        Some((pi, pt)) if pt > 0 && cur.1 > pt => {
            let di = cur.0.saturating_sub(pi);
            let dt = cur.1 - pt;
            Some((1.0 - di as f32 / dt as f32).clamp(0.0, 1.0) * 100.0)
        }
        _ => None,
    };
    (out, cur)
}

// ---------------------------------------------------------------- disk

/// (total bytes, available bytes) of the filesystem holding `path`.
pub fn disk_free(path: &str) -> Option<(u64, u64)> {
    let c_path = std::ffi::CString::new(path).ok()?;
    let mut st: libc::statfs = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::statfs(c_path.as_ptr() as *const libc::c_char, &mut st) };
    if rc != 0 {
        return None;
    }
    let unit = if st.f_frsize > 0 { st.f_frsize } else { st.f_bsize } as u64;
    if unit == 0 {
        return None;
    }
    Some(((st.f_blocks as u64).saturating_mul(unit), (st.f_bavail as u64).saturating_mul(unit)))
}

// ---------------------------------------------------------------- network

/// The interface carrying the default route, and whether it is up. `None` when there is no route at all.
pub fn net_state() -> Option<(String, bool)> {
    let route = fs::read_to_string("/proc/net/route").ok()?;
    for line in route.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() >= 2 && f[1] == "00000000" {
            let iface = f[0].to_string();
            let up = fs::read_to_string(format!("/sys/class/net/{iface}/operstate"))
                .map(|s| s.trim() == "up")
                .unwrap_or(false);
            return Some((iface, up));
        }
    }
    None
}

// ---------------------------------------------------------------- battery

/// (percent, charging) of the first battery found, if any.
pub fn battery() -> Option<(u8, bool)> {
    let entries = fs::read_dir("/sys/class/power_supply").ok()?;
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if !name.starts_with("BAT") {
            continue;
        }
        let cap = fs::read_to_string(e.path().join("capacity"))
            .ok()?
            .trim()
            .parse::<f32>()
            .ok()?;
        let status = fs::read_to_string(e.path().join("status")).unwrap_or_default();
        let charging = status.contains("Charging") || status.contains("Full");
        return Some((cap.round() as u8, charging));
    }
    None
}

// ---------------------------------------------------------------- sound (pactl)

fn pactl(args: &[&str]) -> Option<String> {
    let out = Command::new("pactl").args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).to_string())
}

pub fn volume() -> Option<u32> {
    let s = pactl(&["get-sink-volume", "@DEFAULT_SINK@"])?;
    let slash = s.find('/')?;
    let digits: String = s[slash + 1..]
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits.parse().ok()
}

pub fn set_volume(pct: u32) {
    pactl(&["set-sink-volume", "@DEFAULT_SINK@", &format!("{pct}%")]);
}

pub fn volume_step(delta: i32) {
    let sign = if delta >= 0 { "+" } else { "-" };
    pactl(&["set-sink-volume", "@DEFAULT_SINK@", &format!("{sign}{}%", delta.abs())]);
}

pub fn muted() -> Option<bool> {
    let s = pactl(&["get-sink-mute", "@DEFAULT_SINK@"])?;
    Some(s.contains("yes") || s.contains("true"))
}

pub fn set_mute(m: bool) {
    pactl(&["set-sink-mute", "@DEFAULT_SINK@", if m { "1" } else { "0" }]);
}

// ---------------------------------------------------------------- brightness

pub fn brightness() -> Option<u32> {
    if has_bin("brightnessctl") {
        let out = Command::new("brightnessctl").arg("-m").output().ok()?;
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout).to_string();
            // "0,acpi_video0,45%,1234"
            let pct: String = s
                .split(',')
                .nth(2)?
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            return pct.parse().ok();
        }
    }
    // sysfs fallback
    let base = Path::new("/sys/class/backlight");
    let entries = fs::read_dir(base).ok()?;
    for e in entries.flatten() {
        let cur = fs::read_to_string(e.path().join("brightness")).ok()?;
        let max = fs::read_to_string(e.path().join("max_brightness")).ok()?;
        let (cur, max) = (cur.trim().parse::<f32>().ok()?, max.trim().parse::<f32>().ok()?);
        if max > 0.0 {
            return Some((cur / max * 100.0).round() as u32);
        }
    }
    None
}

pub fn set_brightness(pct: u32) {
    if has_bin("brightnessctl") {
        Command::new("brightnessctl")
            .args(["set", &format!("{pct}%")])
            .status()
            .ok();
        return;
    }
    if let Ok(entries) = fs::read_dir("/sys/class/backlight") {
        for e in entries.flatten() {
            if let (Ok(cur_s), Ok(max_s)) = (
                fs::read_to_string(e.path().join("brightness")),
                fs::read_to_string(e.path().join("max_brightness")),
            ) {
                if let (Ok(max), Ok(_)) = (max_s.trim().parse::<f32>(), cur_s.trim().parse::<f32>()) {
                    if max > 0.0 {
                        let v = (max * pct as f32 / 100.0).round() as u32;
                        let _ = fs::write(e.path().join("brightness"), v.to_string());
                        return;
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------- screenshot

pub fn screenshot() -> Result<(), String> {
    let tries: [(&str, &[&str]); 4] = [
        ("gnome-screenshot", &["-i"]),
        ("flameshot", &["gui"]),
        ("spectacle", &["-b", "-n"]),
        ("grim", &[]),
    ];
    for (bin, args) in tries {
        if has_bin(bin) {
            return Command::new(bin)
                .args(args)
                .spawn()
                .map(|_| ())
                .map_err(|e| e.to_string());
        }
    }
    Err("No screenshot tool found — install gnome-screenshot or flameshot".into())
}

// ---------------------------------------------------------------- media (playerctl / MPRIS)

#[derive(Clone, Debug)]
pub struct Track {
    pub status: String,
    pub title: String,
    pub artist: String,
}

pub fn player() -> Option<Track> {
    let out = Command::new("playerctl")
        .args(["metadata", "--format", "{{status}}\t{{title}}\t{{artist}}"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout);
    let s = s.trim();
    if s.is_empty() || s.contains("No players") {
        return None;
    }
    let mut f = s.split('\t');
    let status = f.next()?.to_string();
    let title = f.next().unwrap_or("").to_string();
    let artist = f.next().unwrap_or("").to_string();
    Some(Track { status, title, artist })
}

pub fn player_cmd(cmd: &str) {
    Command::new("playerctl").arg(cmd).status().ok();
}

// ---------------------------------------------------------------- clipboard

fn clip_tool() -> Option<(&'static str, Vec<&'static str>)> {
    let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
    if wayland && has_bin("wl-paste") && has_bin("wl-copy") {
        return Some(("wl-", vec!["paste", "copy"]));
    }
    if has_bin("xclip") {
        return Some(("xclip", vec![]));
    }
    if wayland && has_bin("wl-paste") {
        return Some(("wl-", vec!["paste", "copy"]));
    }
    None
}

pub fn clipboard_read() -> Option<String> {
    let (tool, _) = clip_tool()?;
    if tool == "wl-" {
        let out = Command::new("wl-paste").args(["--no-newline"]).output().ok()?;
        if out.status.success() {
            return Some(String::from_utf8_lossy(&out.stdout).to_string());
        }
        None
    } else {
        let out = Command::new("xclip")
            .args(["-selection", "clipboard", "-o"])
            .output()
            .ok()?;
        if out.status.success() {
            return Some(String::from_utf8_lossy(&out.stdout).to_string());
        }
        None
    }
}

pub fn clipboard_write(text: &str) -> bool {
    if has_bin("wl-copy") && std::env::var_os("WAYLAND_DISPLAY").is_some() {
        let mut child = match Command::new("wl-copy").stdin(Stdio::piped()).spawn() {
            Ok(c) => c,
            Err(_) => return false,
        };
        if let Some(mut si) = child.stdin.take() {
            let _ = si.write_all(text.as_bytes());
        }
        return child.wait().map(|s| s.success()).unwrap_or(false);
    }
    if has_bin("xclip") {
        let mut child = match Command::new("xclip")
            .args(["-selection", "clipboard"])
            .stdin(Stdio::piped())
            .spawn()
        {
            Ok(c) => c,
            Err(_) => return false,
        };
        if let Some(mut si) = child.stdin.take() {
            let _ = si.write_all(text.as_bytes());
        }
        return child.wait().map(|s| s.success()).unwrap_or(false);
    }
    false
}

// ---------------------------------------------------------------- apps

pub struct AppEntry {
    pub id: String,
    pub name: String,
    pub icon: String,
}

pub fn apps() -> Vec<AppEntry> {
    let mut out = Vec::new();
    for info in gtk::gio::AppInfo::all() {
        let Some(id) = info.id() else { continue };
        if id.is_empty() || !id.ends_with(".desktop") {
            continue;
        }
        let name = info.name().to_string();
        let name = if name.is_empty() {
            id.trim_end_matches(".desktop").to_string()
        } else {
            name
        };
        out.push(AppEntry {
            icon: id.trim_end_matches(".desktop").to_string(),
            id: id.to_string(),
            name,
        });
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

pub fn launch(id: &str) -> bool {
    gtk::gio::AppInfo::all()
        .into_iter()
        .find(|i| i.id().as_deref() == Some(id))
        .map(|i| i.launch(&[], None::<&gtk::gio::AppLaunchContext>).is_ok())
        .unwrap_or(false)
}

/// Open a URL in the default browser.
pub fn open_url(url: &str) -> bool {
    Command::new("xdg-open")
        .arg(url)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn has_bin(name: &str) -> bool {
    std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).any(|d| d.join(name).exists()))
        .unwrap_or(false)
}