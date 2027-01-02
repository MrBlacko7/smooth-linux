//! Quick settings: the panel Win+A opens on Windows — the wide tiles that say how things stand
//! (Wi-Fi, Bluetooth, sound, power), the brightness and volume sliders, the small tiles, and the
//! battery, lock and power at the bottom. Same tiles, same order, same look as the upstream
//! screenshot; the actions are the Linux stand-ins (nmcli, pactl, brightnessctl, gsettings).

use std::process::Command;

use gtk::prelude::*;
use smooth_core::config::{Config, Tile};

use crate::{settings, sys};

fn cap(args: &[&str]) -> String {
    Command::new(args[0])
        .args(&args[1..])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

fn fire(args: &[&str]) {
    let _ = Command::new(args[0])
        .args(&args[1..])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
}

/// The network the Wi-Fi is connected to, the way the wide tile names it.
fn ssid() -> Option<String> {
    if !sys::has_bin("nmcli") {
        return None;
    }
    let out = cap(&[
        "nmcli",
        "-t",
        "-f",
        "ACTIVE,SSID",
        "dev",
        "wifi",
    ]);
    out.lines()
        .find_map(|l| l.split_once(':').filter(|(a, _)| *a == "yes").map(|(_, b)| b.to_string()))
        .filter(|s| !s.is_empty())
}

fn wifi_on() -> bool {
    sys::has_bin("nmcli") && cap(&["nmcli", "radio", "wifi"]) == "enabled"
}

fn bluetooth_on() -> Option<bool> {
    if !sys::has_bin("bluetoothctl") {
        return None;
    }
    let out = cap(&["bluetoothctl", "show"]);
    if out.is_empty() {
        return None;
    }
    Some(out.contains("Powered: yes"))
}

fn power_profile() -> String {
    if sys::has_bin("powerprofilesctl") {
        let p = cap(&["powerprofilesctl", "get"]);
        if !p.is_empty() {
            return p;
        }
    }
    "Balanced".to_string()
}

/// Percent and how long is left, `78% · 5h 12m`, or nothing on a desktop.
fn battery_line() -> Option<String> {
    let (pct, charging) = sys::battery()?;
    let dir = std::path::Path::new("/sys/class/power_supply").join(
        std::fs::read_dir("/sys/class/power_supply")
            .ok()?
            .flatten()
            .find(|e| e.file_name().to_string_lossy().starts_with("BAT"))?
            .file_name(),
    );
    let left = if charging {
        std::fs::read_to_string(dir.join("time_to_full_now"))
            .ok()
            .and_then(|v| v.trim().parse::<i64>().ok())
    } else {
        std::fs::read_to_string(dir.join("time_to_empty_now"))
            .ok()
            .and_then(|v| v.trim().parse::<i64>().ok())
    };
    let tail = match left {
        Some(s) if s > 0 => {
            let m = s / 60;
            format!(" · {}h {:02}m", m / 60, m % 60)
        }
        _ => String::new(),
    };
    Some(format!("{}{}{}", if charging { "⚡ " } else { "" }, pct, tail))
}

fn tile_icon(t: Tile) -> &'static str {
    match t {
        Tile::Network => "📶",
        Tile::Bluetooth => "📡",
        Tile::Sound => "🔊",
        Tile::Power => "⚡",
        Tile::Vpn => "🔒",
        Tile::Quiet => "🔕",
        Tile::Focus => "🎯",
        Tile::Theme => "🎨",
        Tile::Screenshot => "📸",
        Tile::ColourPicker => "🖌",
        Tile::NightLight => "🌙",
        Tile::DarkMode => "🌑",
        Tile::Airplane => "✈",
        Tile::Hotspot => "📡",
        Tile::BatterySaver => "🔋",
        Tile::Microphones => "🎤",
        Tile::Cast => "📺",
        Tile::Project => "🖥",
        Tile::Accessibility => "♿",
    }
}

fn tile_name(t: Tile) -> &'static str {
    match t {
        Tile::Network => "Wi-Fi",
        Tile::Bluetooth => "Bluetooth",
        Tile::Sound => "Sound",
        Tile::Power => "Power",
        Tile::Vpn => "VPN",
        Tile::Quiet => "Quiet",
        Tile::Focus => "Focus",
        Tile::Theme => "Theme",
        Tile::Screenshot => "Screenshot",
        Tile::ColourPicker => "Colour picker",
        Tile::NightLight => "Night light",
        Tile::DarkMode => "Dark",
        Tile::Airplane => "Airplane",
        Tile::Hotspot => "Hotspot",
        Tile::BatterySaver => "Battery saver",
        Tile::Microphones => "Mute mics",
        Tile::Cast => "Cast",
        Tile::Project => "Second screen",
        Tile::Accessibility => "Accessibility",
    }
}

/// What a tile does, and whether it ends up on. `None`: it just opens something.
fn press(t: Tile) -> Option<bool> {
    match t {
        Tile::Network => {
            if sys::has_bin("nmcli") {
                let on = !wifi_on();
                fire(&["nmcli", "radio", "wifi", if on { "on" } else { "off" }]);
                Some(on)
            } else {
                None
            }
        }
        Tile::Airplane => {
            if sys::has_bin("nmcli") {
                let on = wifi_on();
                fire(&["nmcli", "radio", "all", if on { "off" } else { "on" }]);
                Some(!on)
            } else {
                None
            }
        }
        Tile::Bluetooth => match bluetooth_on() {
            Some(on) => {
                fire(&["bluetoothctl", "power", if on { "off" } else { "on" }]);
                Some(!on)
            }
            None => None,
        },
        Tile::Sound => {
            let m = sys::muted().unwrap_or(false);
            sys::set_mute(!m);
            Some(!m)
        }
        Tile::Microphones => {
            let s = cap(&["pactl", "get-source-mute", "@DEFAULT_SOURCE@"]);
            let m = s.contains("yes") || s.contains("true");
            fire(&["pactl", "set-source-mute", "@DEFAULT_SOURCE@", if m { "0" } else { "1" }]);
            Some(!m)
        }
        Tile::Power => {
            if sys::has_bin("powerprofilesctl") {
                let next = match power_profile().as_str() {
                    "power-saver" => "balanced",
                    "balanced" => "performance",
                    _ => "power-saver",
                };
                fire(&["powerprofilesctl", "set", next]);
            }
            None
        }
        Tile::BatterySaver => {
            if sys::has_bin("powerprofilesctl") {
                let on = power_profile() != "power-saver";
                fire(&["powerprofilesctl", "set", if on { "power-saver" } else { "balanced" }]);
                Some(on)
            } else {
                None
            }
        }
        Tile::DarkMode => {
            let dark = !sys::is_dark();
            sys::set_dark(dark);
            Some(dark)
        }
        Tile::NightLight => {
            let on = !sys::night_light();
            sys::set_night_light(on);
            Some(on)
        }
        Tile::Quiet => {
            // The stand-in for do not disturb: banners off until it is turned back on.
            let banners = sys::gsettings_get("org.gnome.desktop.notifications", "show-banners")
                .as_deref()
                != Some("false");
            sys::gsettings_set(
                "org.gnome.desktop.notifications",
                "show-banners",
                if banners { "false" } else { "true" },
            );
            Some(!banners)
        }
        Tile::Screenshot => {
            let _ = sys::screenshot();
            None
        }
        Tile::ColourPicker => {
            for b in ["gcolor3", "kcolorchooser", "gnome-color-picker", "colorful"] {
                if sys::has_bin(b) {
                    fire(&[b]);
                    return None;
                }
            }
            None
        }
        Tile::Project => {
            fire(&["gnome-control-center", "display"]);
            None
        }
        Tile::Cast => {
            fire(&["gnome-control-center", "displays"]);
            None
        }
        Tile::Accessibility => {
            fire(&["gnome-control-center", "accessibility"]);
            None
        }
        Tile::Focus => {
            // Focus Assistant on GNOME is do-not-disturb: banners off, and
            // remember the choice in Smooth's own alerts setting.
            let banners = sys::gsettings_get("org.gnome.desktop.notifications", "show-banners")
                .as_deref()
                != Some("false");
            sys::gsettings_set(
                "org.gnome.desktop.notifications",
                "show-banners",
                if banners { "false" } else { "true" },
            );
            let mut c = Config::load(&crate::config_path());
            c.alerts.do_not_disturb = !banners;
            let _ = c.save(&crate::config_path());
            Some(!banners)
        }
        Tile::Theme => {
            // Cycle Auto -> Dark -> Light -> Auto and persist it.
            let mut c = Config::load(&crate::config_path());
            c.look.theme = match c.look.theme {
                smooth_core::config::Theme::Auto => smooth_core::config::Theme::Dark,
                smooth_core::config::Theme::Dark => smooth_core::config::Theme::Light,
                smooth_core::config::Theme::Light => smooth_core::config::Theme::Auto,
            };
            let _ = c.save(&crate::config_path());
            Some(matches!(c.look.theme, smooth_core::config::Theme::Dark))
        }
        Tile::Vpn => {
            if sys::has_bin("nmcli") {
                let out = cap(&["nmcli", "-t", "-f", "NAME,TYPE,STATE", "connection", "show"]);
                let vpn = out.lines().find_map(|l| {
                    let p: Vec<&str> = l.split(':').collect();
                    (p.len() >= 3 && p[1] == "vpn").then(|| p[0].to_string())
                });
                if let Some(name) = vpn {
                    let active = out.lines().any(|l| {
                        let p: Vec<&str> = l.split(':').collect();
                        p.len() >= 3 && p[0] == name && p[2] == "activated"
                    });
                    fire(&["nmcli", "connection", if active { "down" } else { "up" }, &name]);
                    return Some(!active);
                }
            }
            fire(&["notify-send", "Smooth", "No VPN connection configured"]);
            None
        }
        Tile::Hotspot => {
            if sys::has_bin("nmcli") {
                let devs = cap(&["nmcli", "-t", "-f", "DEVICE,TYPE", "dev", "status"]);
                let wifi = devs
                    .lines()
                    .find_map(|l| l.split_once(':').filter(|(_, t)| *t == "wifi").map(|(d, _)| d.to_string()));
                if let Some(dev) = wifi {
                    let conns = cap(&["nmcli", "-t", "-f", "NAME,TYPE", "connection", "show", "--active"]);
                    if let Some(hs) = conns.lines().find_map(|l| l.split_once(':').filter(|(_, t)| *t == "wifi").map(|(n, _)| n.to_string())) {
                        fire(&["nmcli", "connection", "down", &hs]);
                        return Some(false);
                    }
                    fire(&["nmcli", "dev", "wifi", "hotspot", &dev]);
                    return Some(true);
                }
            }
            fire(&["notify-send", "Smooth", "Hotspot unavailable"]);
            None
        }
    }
}

/// The sub-label of a wide tile: what it is connected to or set to.
fn sub_of(t: Tile) -> String {
    match t {
        Tile::Network => ssid().unwrap_or_else(|| "Not connected".to_string()),
        Tile::Bluetooth => match bluetooth_on() {
            Some(true) => "On".to_string(),
            Some(false) => "Off".to_string(),
            None => "No adapter".to_string(),
        },
        Tile::Sound => match sys::muted() {
            Some(true) => "Muted".to_string(),
            _ => format!("{}%", sys::volume().unwrap_or(0)),
        },
        Tile::Power => power_profile(),
        _ => String::new(),
    }
}

pub fn show(sheet: String) {
    let cfg = Config::load(&crate::config_path());

    let win = gtk::Window::builder()
        .title("Smooth")
        .build();
    win.set_decorated(false);
    crate::drag::make_draggable(&win, &crate::drag::grab_handle());
    win.set_default_size(360, 560);
    win.add_css_class("panel");
    let provider = gtk::CssProvider::new();
    let _ = provider.load_from_data(sheet.as_str());
    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let root = gtk::Box::new(gtk::Orientation::Vertical, 10);
    root.set_margin_top(14);
    root.set_margin_bottom(14);
    root.set_margin_start(14);
    root.set_margin_end(14);
    win.set_child(Some(&root));

    // The wide tiles, two by two, in the order the config keeps them.
    let mut wide: Vec<Tile> = cfg.quick.tiles.iter().copied().filter(|t| t.wide()).collect();
    if wide.is_empty() {
        wide = vec![Tile::Network, Tile::Bluetooth, Tile::Sound, Tile::Power];
    }
    wide.truncate(4);
    let grid = gtk::Grid::new();
    grid.set_column_spacing(8);
    grid.set_row_spacing(8);
    let mut sub_labels: Vec<gtk::Label> = Vec::new();
    for (i, t) in wide.iter().enumerate() {
        let tile = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        tile.add_css_class("qs-tile");
        let ico = gtk::Label::new(Some(tile_icon(*t)));
        ico.add_css_class("qs-ico");
        let col = gtk::Box::new(gtk::Orientation::Vertical, 0);
        col.set_vexpand(true);
        let name = gtk::Label::new(Some(tile_name(*t)));
        name.set_halign(gtk::Align::Start);
        let sub = gtk::Label::new(Some(&sub_of(*t)));
        sub.add_css_class("island-dim");
        sub.set_halign(gtk::Align::Start);
        sub.set_ellipsize(gtk::pango::EllipsizeMode::End);
        col.append(&name);
        col.append(&sub);
        let chev = gtk::Label::new(Some("›"));
        chev.add_css_class("island-dim");
        tile.append(&ico);
        tile.append(&col);
        tile.append(&chev);
        sub_labels.push(sub.clone());
        let btn = gtk::Button::new();
        btn.set_child(Some(&tile));
        btn.add_css_class("flat");
        btn.connect_clicked({
            let t = *t;
            let sub = sub.clone();
            let tile = tile.clone();
            move |_| {
                if let Some(on) = press(t) {
                    if on {
                        tile.add_css_class("on");
                    } else {
                        tile.remove_css_class("on");
                    }
                }
                sub.set_text(&sub_of(t));
            }
        });
        grid.attach(&btn, (i % 2) as i32, (i / 2) as i32, 1, 1);
    }
    root.append(&grid);

    // The sliders: brightness and volume, with the percent written when the setting says so.
    let sliders = gtk::Box::new(gtk::Orientation::Vertical, 6);
    let mut pct_labels: Vec<gtk::Label> = Vec::new();
    for (ico, value, set) in [
        ("☀", sys::brightness().unwrap_or(60), false),
        ("🔊", sys::volume().unwrap_or(50), true),
    ] {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let i = gtk::Label::new(Some(ico));
        i.add_css_class("qs-ico");
        let s = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 100.0, 1.0);
        s.set_value(value as f64);
        s.set_draw_value(false);
        s.set_hexpand(true);
        let pct = gtk::Label::new(Some(&format!("{value}%")));
        pct.add_css_class("island-dim");
        pct.set_visible(cfg.quick.percent);
        pct_labels.push(pct.clone());
        let pct2 = pct.clone();
        s.connect_value_changed(move |s| {
            let v = s.value() as u32;
            pct2.set_text(&format!("{v}%"));
            if set {
                sys::set_volume(v);
            } else {
                sys::set_brightness(v);
            }
        });
        row.append(&i);
        row.append(&s);
        row.append(&pct);
        sliders.append(&row);
    }
    root.append(&sliders);

    // The small tiles, four to a row, in the config's order.
    let small: Vec<Tile> = cfg.quick.tiles.iter().copied().filter(|t| !t.wide()).collect();
    let small: Vec<Tile> = if small.is_empty() {
        vec![
            Tile::Quiet,
            Tile::Focus,
            Tile::DarkMode,
            Tile::Screenshot,
            Tile::ColourPicker,
            Tile::NightLight,
            Tile::Cast,
            Tile::Accessibility,
        ]
    } else {
        small
    };
    let tiles_grid = gtk::Grid::new();
    tiles_grid.set_column_spacing(6);
    tiles_grid.set_row_spacing(6);
    for (i, t) in small.iter().enumerate().take(8) {
        let tile = gtk::Box::new(gtk::Orientation::Vertical, 4);
        tile.add_css_class("qs-grid");
        let ico = gtk::Label::new(Some(tile_icon(*t)));
        let name = gtk::Label::new(Some(tile_name(*t)));
        name.add_css_class("island-dim");
        name.set_lines(2);
        name.set_ellipsize(gtk::pango::EllipsizeMode::End);
        name.set_wrap(true);
        tile.append(&ico);
        tile.append(&name);
        let btn = gtk::Button::new();
        btn.set_child(Some(&tile));
        btn.add_css_class("flat");
        btn.connect_clicked({
            let t = *t;
            let tile = tile.clone();
            move |_| {
                if let Some(on) = press(t) {
                    // The tile lights while it is on, the way the screenshot's Dark tile does.
                    if on {
                        tile.add_css_class("on");
                    } else {
                        tile.remove_css_class("on");
                    }
                }
            }
        });
        tiles_grid.attach(&btn, (i % 4) as i32, (i / 4) as i32, 1, 1);
    }
    root.append(&tiles_grid);

    // The bottom: the battery, and the lock and power of the screenshot.
    let foot = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    if let Some(line) = battery_line() {
        let b = gtk::Label::new(Some(&line));
        b.add_css_class("island-dim");
        foot.append(&b);
    }
    let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    foot.append(&spacer);
    let lock = gtk::Button::with_label("🔒");
    lock.add_css_class("flat");
    lock.set_tooltip_text(Some("Lock the screen"));
    lock.connect_clicked(|_| fire(&["loginctl", "lock-session"]));
    foot.append(&lock);
    let gear = gtk::Button::with_label("⚙");
    gear.add_css_class("flat");
    gear.set_tooltip_text(Some("Settings"));
    gear.connect_clicked(|_| fire(&["smooth", "--settings"]));
    foot.append(&gear);
    let power_btn = gtk::Button::with_label("⏻");
    power_btn.add_css_class("flat");
    power_btn.set_tooltip_text(Some("Power"));
    let pop = gtk::Popover::new();
    let menu = gtk::Box::new(gtk::Orientation::Vertical, 2);
    menu.add_css_class("panel");
    menu.set_size_request(160, -1);
    for (lbl, args) in [
        ("Log out", vec!["loginctl", "terminate-session"]),
        ("Restart", vec!["systemctl", "reboot"]),
        ("Shut down", vec!["systemctl", "poweroff"]),
    ] {
        let b = gtk::Button::with_label(lbl);
        b.add_css_class("row");
        let a: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        b.connect_clicked(move |_| {
            let mut c = Command::new(&a[0]);
            c.args(&a[1..]);
            let _ = c.spawn();
        });
        menu.append(&b);
    }
    pop.set_child(Some(&menu));
    pop.set_parent(&power_btn);
    let pop2 = pop.clone();
    power_btn.connect_clicked(move |_| pop2.popup());
    foot.append(&power_btn);
    root.append(&foot);

    // Keep the wide tiles' sub-labels true while the panel is open.
    let subs = sub_labels.clone();
    let wide2 = wide.clone();
    std::mem::forget(gtk::glib::timeout_add_seconds_local(3, move || {
        for (i, t) in wide2.iter().enumerate() {
            if let Some(l) = subs.get(i) {
                l.set_text(&sub_of(*t));
            }
        }
        gtk::glib::ControlFlow::Continue
    }));

    win.present();
    let loop_ = gtk::glib::MainLoop::new(None, false);
    let l2 = loop_.clone();
    win.connect_destroy(move |_| l2.quit());
    loop_.run();
}

// The settings window is reachable from here too, the way the quick panel's gear would be.
#[allow(dead_code)]
fn open_settings() {
    let cfg = Config::load(&crate::config_path());
    let sheet = crate::ui::sheet_for(&cfg);
    settings::show(sheet);
}