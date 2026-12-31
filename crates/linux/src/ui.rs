//! The bar — the first visible piece of the Linux shell: floating glass islands on the
//! configured edge of the screen. Reads the same `config.toml` the Windows build writes.

use gtk::prelude::*;
use gtk4_layer_shell::{Edge as LEdge, KeyboardMode, Layer, LayerShell};
use smooth_core::config::{Config, Edge, Theme};
use smooth_shapes::color::{self, Color, Palette};

use crate::{css, stats, sys, web};

const BAR_H: i32 = 46;

fn edge_of(edge: Edge) -> LEdge {
    match edge {
        Edge::Top => LEdge::Top,
        _ => LEdge::Bottom,
    }
}

/// The accent colour: the setting's `#rrggbb`, else the wallpaper's dominant colour,
/// else Smooth blue.
fn accent_of(look: &smooth_core::config::Look) -> Color {
    if let Some(c) = Color::parse(&look.accent) {
        return c;
    }
    if let Some(path) = sys::wallpaper_path() {
        if let Ok(reader) = image::ImageReader::open(&path) {
            if let Ok(img) = reader.decode() {
                let rgba = img.to_rgba8();
                if let Some(c) = color::accent(rgba.as_raw()) {
                    return c;
                }
            }
        }
    }
    color::rgb(0x60cdff)
}

pub fn show_bar(app: &gtk::Application, cfg: &Config) {
    let dark = match cfg.look.theme {
        Theme::Dark => true,
        Theme::Light => false,
        Theme::Auto => sys::is_dark(),
    };
    let pal = Palette::new(dark, accent_of(&cfg.look), cfg.look.tint);
    let radius = (cfg.look.corners.clamp(0.0, 100.0) / 100.0 * 24.0).max(4.0);
    let sheet = css::sheet(&pal, &cfg.look, radius, 14.0);

    let provider = gtk::CssProvider::new();
    let _ = provider.load_from_data(sheet.as_str());
    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let win = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Smooth")
        .build();
    win.set_decorated(false);
    win.init_layer_shell();
    let edge = edge_of(cfg.bar.edge);
    win.set_layer(Layer::Bottom);
    win.set_anchor(edge, true);
    win.set_anchor(LEdge::Left, true);
    win.set_anchor(LEdge::Right, true);
    win.set_keyboard_mode(KeyboardMode::None);
    win.set_exclusive_zone(BAR_H);
    win.set_margin(edge, 6);
    win.set_margin(LEdge::Left, 6);
    win.set_margin(LEdge::Right, 6);

    let root = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(8)
        .build();
    root.add_css_class("bar-sheet");

    // Left island: the menu, opening the app list.
    let menu = gtk::Button::with_label("⊞ Smooth");
    menu.add_css_class("flat");
    menu.add_css_class("island");
    menu.set_tooltip_text(Some("Smooth menu"));
    let pop = gtk::Popover::new();
    let list = gtk::Box::new(gtk::Orientation::Vertical, 2);
    list.add_css_class("panel");
    list.set_size_request(240, -1);
    for a in sys::apps().into_iter().take(12) {
        let b = gtk::Button::with_label(&a.name);
        b.add_css_class("row");
        let id = a.id.clone();
        b.connect_clicked(move |_| {
            sys::launch(&id);
        });
        list.append(&b);
    }
    pop.set_child(Some(&list));
    pop.set_parent(&menu);
    let pop2 = pop.clone();
    menu.connect_clicked(move |_| {
        pop2.popup();
    });
    root.append(&menu);

    // Middle island: the clock.
    let clock = gtk::Label::new(None);
    clock.add_css_class("island");
    clock.set_hexpand(true);
    clock.set_halign(gtk::Align::Center);
    root.append(&clock);
    let clock2 = clock.clone();
    std::mem::forget(gtk::glib::timeout_add_seconds_local(1, move || {
        clock2.set_text(&chrono::Local::now().format("%a %d %b   %H:%M").to_string());
        gtk::glib::ControlFlow::Continue
    }));

    // System islands: CPU, memory, disk, network — the load islands of the Windows bar,
    // sampled every two seconds from /proc and statfs.
    let cpu_l = gtk::Label::new(None);
    cpu_l.add_css_class("island");
    cpu_l.set_text("CPU –");
    let mem_l = gtk::Label::new(None);
    mem_l.add_css_class("island");
    mem_l.set_text("MEM –");
    let disk_l = gtk::Label::new(None);
    disk_l.add_css_class("island");
    disk_l.set_text("DISK –");
    let net_l = gtk::Label::new(None);
    net_l.add_css_class("island");
    net_l.set_text("↓– ↑–");
    root.append(&cpu_l);
    root.append(&mem_l);
    root.append(&disk_l);
    root.append(&net_l);
    let mut cpu_s = stats::Cpu::new();
    let mut net_s = stats::Net::new();
    let (c2, m2, d2, n2) = (cpu_l.clone(), mem_l.clone(), disk_l.clone(), net_l.clone());
    std::mem::forget(gtk::glib::timeout_add_seconds_local(2, move || {
        if let Some(p) = cpu_s.percent() {
            c2.set_text(&format!("CPU {p:.0}%"));
        }
        if let Some(m) = stats::mem_percent() {
            m2.set_text(&format!("MEM {m:.0}%"));
        }
        if let Some(d) = stats::disk_percent("/") {
            d2.set_text(&format!("DISK {d:.0}%"));
        }
        if let Some((down, up)) = net_s.rates() {
            n2.set_text(&format!(
                "↓ {}  ↑ {}",
                stats::human(down),
                stats::human(up)
            ));
        }
        gtk::glib::ControlFlow::Continue
    }));

    // Right island: the weather, from the same Open-Meteo service as Windows Smooth.
    let wx = gtk::Label::new(None);
    wx.add_css_class("island");
    wx.set_text("…");
    root.append(&wx);
    let shared = web::new_shared();
    if let Some(town) = &cfg.weather.town {
        web::refresh(&shared, town, cfg.weather.units);
    }
    let wx2 = wx.clone();
    let shared2 = shared.clone();
    std::mem::forget(gtk::glib::timeout_add_seconds_local(5, move || {
        let g = shared2.lock().unwrap();
        match &g.now {
            Some(now) => {
                let (desc, sym) = web::code_desc(now.code, now.is_day);
                wx2.set_text(&format!("{sym} {}° {desc}", now.temp.round()));
            }
            None => wx2.set_text("–"),
        }
        gtk::glib::ControlFlow::Continue
    }));

    win.set_child(Some(&root));

    // Right-click anywhere closes the bar — the escape hatch while docking is unresolved.
    let right = gtk::GestureClick::new();
    right.set_button(3);
    let win2 = win.clone();
    right.connect_pressed(move |_, _, _, _| {
        win2.close();
    });
    win.add_controller(right);

    win.present();
}