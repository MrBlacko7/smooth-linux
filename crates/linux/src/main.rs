//! Smooth for Linux — entry point.
//!
//! The Linux shell is being built module by module; this entry point boots
//! the platform layer and reports what it found. See docs/PORTING.md for the
//! state of the port and docs/FEATURES.md for the feature map.

#![allow(dead_code)] // the UI modules are wired up incrementally

mod css;
mod panel;
mod quick;
mod settings;
mod start;
mod stats;
mod sys;
mod ui;
mod web;

use gtk::prelude::*;
use smooth_core::config::Config;
use smooth_shapes::color::{rgb, Palette};
use std::path::PathBuf;

pub fn config_path() -> PathBuf {
    let base = std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())).join(".config")
        });
    base.join("smooth").join("config.toml")
}

/// Bind Super+V to the clipboard panel, the way Win+V opens the clipboard on Windows.
fn ensure_clip_hotkey() {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    if !desktop.contains("GNOME") {
        return;
    }
    let schema = "org.gnome.settings-daemon.plugins.media-keys";
    let list = std::process::Command::new("gsettings")
        .args([schema, "custom-keybindings", "get"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();
    let path = "/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/custom0/";
    if !list.contains(path) {
        let _ = std::process::Command::new("gsettings")
            .args([schema, "custom-keybindings", "set", &format!("['{path}']")])
            .status();
    }
    for (key, value) in [
        ("name", "'Smooth clipboard'"),
        ("command", "'/usr/bin/smooth --clip'"),
        ("binding", "'Super_L+v'"),
    ] {
        let _ = std::process::Command::new("gsettings")
            .args([schema, &format!("custom-keybindings.custom0.{key}"), "set", value])
            .status();
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("--version") | Some("-V") => {
            println!("smooth {} (linux port)", env!("CARGO_PKG_VERSION"));
        }
        Some("--check") => {
            let path = config_path();
            let cfg = Config::load(&path);
            println!("config path : {}", path.display());
            println!(
                "islands     : {} ordered, {} left, {} right",
                cfg.bar.order.len(),
                cfg.bar.left.len(),
                cfg.bar.right.len()
            );
            println!("edge        : {:?}", cfg.bar.edge);
            println!(
                "weather town: {}",
                cfg.weather
                    .town
                    .as_ref()
                    .map(|t| t.name.clone())
                    .unwrap_or_else(|| "(unset)".into())
            );
            let palette = Palette::new(false, rgb(0x60cdff), 0.7);
            println!(
                "palette     : dark={} accent={}",
                palette.dark,
                palette.accent.hex()
            );
        }
        Some("--settings") => {
            let cfg = Config::load(&config_path());
            let sheet = ui::sheet_for(&cfg);
            let app = gtk::Application::builder()
                .application_id("dev.smooth.linux")
                .build();
            app.connect_activate(move |app| settings::show(app, sheet.clone()));
            app.run();
        }
        Some("--quick") => {
            let cfg = Config::load(&config_path());
            let sheet = ui::sheet_for(&cfg);
            let app = gtk::Application::builder()
                .application_id("dev.smooth.linux")
                .build();
            app.connect_activate(move |app| quick::show(app, sheet.clone()));
            app.run();
        }
        Some("--start") => {
            let cfg = Config::load(&config_path());
            let sheet = ui::sheet_for(&cfg);
            let app = gtk::Application::builder()
                .application_id("dev.smooth.linux")
                .build();
            app.connect_activate(move |app| start::show(app, sheet.clone()));
            app.run();
        }
        Some("--panel") | Some("--clip") => {
            let cfg = Config::load(&config_path());
            let sheet = ui::sheet_for(&cfg);
            let app = gtk::Application::builder()
                .application_id("dev.smooth.linux")
                .build();
            app.connect_activate(move |app| panel::show(app, sheet.clone(), true));
            app.run();
        }
        _ => {
            ensure_clip_hotkey();
            let cfg = Config::load(&config_path());
            let app = gtk::Application::builder()
                .application_id("dev.smooth.linux")
                .build();
            app.connect_activate(move |app| ui::show_bar(app, &cfg));
            app.run();
        }
    }
}