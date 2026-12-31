//! Smooth for Linux — entry point.
//!
//! The Linux shell is being built module by module; this entry point boots
//! the platform layer and reports what it found. See docs/PORTING.md for the
//! state of the port and docs/FEATURES.md for the feature map.

#![allow(dead_code)] // the UI modules are wired up incrementally

mod css;
mod stats;
mod sys;
mod ui;
mod web;

use gtk::prelude::*;
use smooth_core::config::Config;
use smooth_shapes::color::{rgb, Palette};
use std::path::PathBuf;

fn config_path() -> PathBuf {
    let base = std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())).join(".config")
        });
    base.join("smooth").join("config.toml")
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
        _ => {
            let cfg = Config::load(&config_path());
            let app = gtk::Application::builder()
                .application_id("dev.smooth.linux")
                .build();
            app.connect_activate(move |app| ui::show_bar(app, &cfg));
            app.run();
        }
    }
}