//! The bar — floating glass islands along the configured edge, laid out the way the upstream bar
//! is laid out: the load islands on the left with the spark and the ring, the pill in the middle,
//! apps and the disk on the right. Paints with the very palette the Windows build uses.

use std::cell::RefCell;
use std::rc::Rc;

use gtk::prelude::*;
use gtk4_layer_shell::{Edge as LEdge, KeyboardMode, Layer, LayerShell};
use smooth_core::config::{Config, Edge, Theme};
use smooth_shapes::color::{self, Color, Palette};

use crate::{css, panel, quick, settings, start, stats, sys, web};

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

/// The palette for a config: a seasonal 60-30-10 palette when one is chosen,
/// else dark or light from the theme, the accent from the setting or the
/// wallpaper. The bar paints its rings and sparks with this too, so the drawn
/// parts match the painted ones.
pub fn palette_for(cfg: &Config) -> Palette {
    if let Some(sp) = crate::glass::season_palette(cfg.look.season) {
        return crate::glass::seasonal_palette(sp, cfg.look.tint);
    }
    let dark = match cfg.look.theme {
        Theme::Dark => true,
        Theme::Light => false,
        Theme::Auto => sys::is_dark(),
    };
    Palette::new(dark, accent_of(&cfg.look), cfg.look.tint)
}

/// The glass sheet CSS for a config: palette from the wallpaper or the setting, the
/// corner radius and font of the look. The bar, the panel and the settings window all
/// paint from this one sheet.
pub fn sheet_for(cfg: &Config) -> String {
    let pal = palette_for(cfg);
    let radius = (cfg.look.corners.clamp(0.0, 100.0) / 100.0 * 24.0).max(4.0);
    css::sheet(&pal, &cfg.look, radius, 14.0)
}

fn tup(c: Color) -> (f32, f32, f32, f32) {
    (c.r, c.g, c.b, c.a.clamp(0.0, 1.0))
}

/// What the drawn parts of the bar share: the CPU history for the spark and the memory
/// fraction for the ring, in the palette's own colours.
struct BarState {
    hist: Vec<f32>,
    cpu: f32,
    mem: f32,
    accent: (f32, f32, f32, f32),
    track: (f32, f32, f32, f32),
}

/// The number of things kept in the clipboard stash, the number the middle pill shows.
fn stash_count() -> usize {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/root".to_string());
    std::fs::read_to_string(format!("{home}/.config/smooth/stash.tsv"))
        .map(|t| t.lines().filter(|l| !l.trim().is_empty()).count())
        .unwrap_or(0)
}

pub fn show_bar(app: &gtk::Application, cfg: &Config) {
    let sheet = sheet_for(cfg);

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
    // Drag handle: left-click, hold, move, release moves the bar on
    // compositors where it is a plain window (GNOME/mutter). On wlroots the
    // layer-shell anchor owns the position, per the protocol.
    let bar_handle = crate::drag::grab_handle();
    crate::drag::make_draggable(&win, &bar_handle);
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

    let pal = palette_for(cfg);
    let state = Rc::new(RefCell::new(BarState {
        hist: Vec::new(),
        cpu: 0.0,
        mem: 0.0,
        accent: tup(pal.accent),
        track: tup(pal.track),
    }));

    let root = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(6)
        .build();
    root.add_css_class("bar-sheet");

    let left = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let right = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    root.append(&left);
    root.append(&right);

    // The Smooth button, opening Start the way the Windows button opens Start.
    let menu = gtk::Button::with_label("⊞ Smooth");
    menu.add_css_class("flat");
    menu.add_css_class("island");
    menu.set_tooltip_text(Some("Start"));
    let sheet_m = sheet.clone();
    menu.connect_clicked(move |_| {
        start::show(sheet_m.clone());
    });
    left.append(&menu);

    // The load islands of the screenshot: the CPU spark, the memory ring, then the network,
    // the weather, the battery and the clock, each in its own island.
    let spark = gtk::DrawingArea::new();
    spark.set_size_request(56, 14);
    let spark_state = state.clone();
    spark.set_draw_func(move |_, cr, w, h| {
        let st = spark_state.borrow();
        if st.hist.len() < 2 {
            return;
        }
        let n = st.hist.len();
        cr.set_line_width(1.6);
        cr.set_source_rgba(
            st.accent.0 as f64,
            st.accent.1 as f64,
            st.accent.2 as f64,
            0.9,
        );
        for (i, v) in st.hist.iter().enumerate() {
            let x = i as f64 / (n - 1) as f64 * (w - 2) as f64 + 1.0;
            let y = (h - 3) as f64 - (*v as f64 / 100.0) * (h - 4) as f64 + 1.0;
            if i == 0 {
                cr.move_to(x, y);
            } else {
                cr.line_to(x, y);
            }
        }
        let _ = cr.stroke();
    });
    let cpu_island = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    cpu_island.add_css_class("island");
    let cpu_l = gtk::Label::new(Some("–"));
    cpu_island.append(&spark);
    cpu_island.append(&cpu_l);
    left.append(&cpu_island);

    let ring = gtk::DrawingArea::new();
    ring.set_size_request(16, 16);
    let ring_state = state.clone();
    ring.set_draw_func(move |_, cr, w, h| {
        let st = ring_state.borrow();
        let cx = w as f64 / 2.0;
        let cy = h as f64 / 2.0;
        let r = (w.min(h) as f64 / 2.0) - 2.0;
        cr.set_line_width(2.6);
        cr.set_source_rgba(
            st.track.0 as f64,
            st.track.1 as f64,
            st.track.2 as f64,
            st.track.3 as f64,
        );
        cr.arc(cx, cy, r, 0.0, std::f64::consts::TAU);
        let _ = cr.stroke();
        let frac = (st.mem as f64 / 100.0).clamp(0.0, 1.0);
        if frac > 0.0 {
            cr.set_source_rgba(
                st.accent.0 as f64,
                st.accent.1 as f64,
                st.accent.2 as f64,
                0.95,
            );
            cr.arc(cx, cy, r, -std::f64::consts::TAU / 4.0, -std::f64::consts::TAU / 4.0 + std::f64::consts::TAU * frac);
            let _ = cr.stroke();
        }
    });
    let mem_island = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    mem_island.add_css_class("island");
    let mem_l = gtk::Label::new(Some("–"));
    let mem_gb = gtk::Label::new(None);
    mem_gb.add_css_class("island-dim");
    mem_island.append(&ring);
    mem_island.append(&mem_l);
    mem_island.append(&mem_gb);
    left.append(&mem_island);

    let net_l = gtk::Label::new(Some("↓– ↑–"));
    let net_island = gtk::Label::new(None);
    net_island.add_css_class("island");
    net_island.set_text("↓– ↑–");
    left.append(&net_island);
    let _ = net_l;

    let wx = gtk::Label::new(Some("…"));
    let wx_island = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    wx_island.add_css_class("island");
    let wx_sym = gtk::Label::new(Some("⛅"));
    let wx_temp = gtk::Label::new(Some("–"));
    wx_island.append(&wx_temp);
    wx_island.append(&wx_sym);
    left.append(&wx_island);
    let _ = wx;

    let bat_l = gtk::Label::new(Some(""));
    let bat_island = gtk::Label::new(None);
    bat_island.add_css_class("island");
    left.append(&bat_island);
    let _ = bat_l;

    let clock_island = gtk::Label::new(None);
    clock_island.add_css_class("island");
    left.append(&clock_island);

    // The pill in the middle: the running timer, the music, the clipboard count — a click
    // grows it into the home panel.
    let pill = gtk::Label::new(None);
    pill.add_css_class("island");
    pill.add_css_class("pill");
    pill.set_hexpand(true);
    pill.set_halign(gtk::Align::Center);
    let click = gtk::GestureClick::new();
    click.set_button(1);
    let sheet2 = sheet.clone();
    click.connect_pressed(move |_, _, _, _| {
        panel::show(sheet2.clone(), false);
    });
    pill.add_controller(click);
    root.append(&pill);
    // The pill sits between the two clusters: move it into the root order by rebuilding the
    // root with left, pill, right.
    root.remove(&left);
    root.remove(&pill);
    root.remove(&right);
    root.append(&left);
    root.append(&pill);
    root.append(&right);

    // The right of the screenshot: the pinned apps, the disk left, and the night light.
    let all_apps = gtk::gio::AppInfo::all();
    let apps_island = gtk::Box::new(gtk::Orientation::Horizontal, 2);
    apps_island.add_css_class("island");
    for a in sys::apps().into_iter().take(6) {
        let icon = all_apps
            .iter()
            .find(|i| i.id().as_deref() == Some(a.id.as_str()))
            .and_then(|i| i.icon())
            .map(|ic| {
                let img = gtk::Image::from_gicon(&ic);
                img.set_pixel_size(18);
                img
            })
            .unwrap_or_else(|| {
                let img = gtk::Image::from_icon_name(&a.icon);
                img.set_pixel_size(18);
                img
            });
        let btn = gtk::Button::new();
        btn.set_child(Some(&icon));
        btn.add_css_class("flat");
        btn.set_tooltip_text(Some(&a.name));
        let id = a.id.clone();
        btn.connect_clicked(move |_| {
            sys::launch(&id);
        });
        apps_island.append(&btn);
    }
    right.append(&apps_island);

    let disk_island = gtk::Label::new(None);
    disk_island.add_css_class("island");
    disk_island.set_text("–");
    right.append(&disk_island);

    let moon = gtk::Button::with_label("☾");
    moon.add_css_class("flat");
    moon.add_css_class("island");
    moon.set_tooltip_text(Some("Night light"));
    moon.connect_clicked(|_| {
        sys::set_night_light(!sys::night_light());
    });
    right.append(&moon);

    win.set_child(Some(&root));

    // One second: the clock, the battery and the pill.
    let clock_t = clock_island.clone();
    let bat_t = bat_island.clone();
    let pill_t = pill.clone();
    std::mem::forget(gtk::glib::timeout_add_seconds_local(1, move || {
        clock_t.set_text(&chrono::Local::now().format("%a %d  %H:%M").to_string());
        if let Some((pct, charging)) = sys::battery() {
            bat_t.set_text(&format!("{}{}%", if charging { "⚡ " } else { "" }, pct));
        } else {
            bat_t.set_text("");
        }
        if let Some(end) = *panel::TIMER.lock().unwrap() {
            let now = std::time::Instant::now();
            if now < end {
                let left = end - now;
                pill_t.set_text(&format!("⏱ {}:{:02}", left.as_secs() / 60, left.as_secs() % 60));
                return gtk::glib::ControlFlow::Continue;
            }
            *panel::TIMER.lock().unwrap() = None;
            let _ = std::process::Command::new("notify-send")
                .args(["Smooth", "Timer finished"])
                .spawn();
        }
        let st = std::process::Command::new("playerctl")
            .arg("status")
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();
        if st == "Playing" || st == "Paused" {
            if let Ok(o) = std::process::Command::new("playerctl")
                .args(["metadata", "--format", "{{title}}"])
                .output()
            {
                let t = String::from_utf8_lossy(&o.stdout).trim().to_string();
                if !t.is_empty() {
                    pill_t.set_text(&format!("♪ {t}"));
                    return gtk::glib::ControlFlow::Continue;
                }
            }
        }
        let n = stash_count();
        if n > 0 {
            pill_t.set_text(&format!("⧉ {n}"));
        } else {
            pill_t.set_text("⊙ Smooth");
        }
        gtk::glib::ControlFlow::Continue
    }));

    // Two seconds: the load islands — the spark, the ring, the network and the disk.
    let mut cpu_s = stats::Cpu::new();
    let mut net_s = stats::Net::new();
    let (c2, m2, g2, n2, d2) = (cpu_l.clone(), mem_l.clone(), mem_gb.clone(), net_island.clone(), disk_island.clone());
    let (spark2, ring2) = (spark.clone(), ring.clone());
    let state2 = state.clone();
    std::mem::forget(gtk::glib::timeout_add_seconds_local(2, move || {
        if let Some(p) = cpu_s.percent() {
            let mut st = state2.borrow_mut();
            st.cpu = p;
            st.hist.push(p);
            if st.hist.len() > 40 {
                st.hist.remove(0);
            }
            st.mem = stats::mem_percent().unwrap_or(0.0);
            c2.set_text(&format!("{p:.0}%"));
            drop(st);
            spark2.queue_draw();
            ring2.queue_draw();
        }
        if let Some(m) = stats::mem_percent() {
            m2.set_text(&format!("{m:.0}%"));
        }
        if let Some(b) = stats::mem_used_human() {
            g2.set_text(&b);
        }
        if let Some((down, up)) = net_s.rates() {
            n2.set_text(&format!("↓ {} ↑ {}", stats::human(down), stats::human(up)));
        }
        if let Some(free) = stats::disk_free_human("/") {
            d2.set_text(&free);
        }
        gtk::glib::ControlFlow::Continue
    }));

    // The weather, from the same Open-Meteo service as Windows Smooth.
    let shared = web::new_shared();
    if let Some(town) = &cfg.weather.town {
        web::refresh(&shared, town, cfg.weather.units);
    }
    let wx_t = wx_island.clone();
    let shared2 = shared.clone();
    let wx_temp2 = wx_temp.clone();
    let wx_sym2 = wx_sym.clone();
    std::mem::forget(gtk::glib::timeout_add_seconds_local(5, move || {
        let g = shared2.lock().unwrap();
        match &g.now {
            Some(now) => {
                let (desc, sym) = web::code_desc(now.code, now.is_day);
                wx_t.set_tooltip_text(Some(desc));
                // The island holds the temperature and the symbol; the word is the tooltip.
                wx_temp2.set_text(&format!("{}°", now.temp.round()));
                wx_sym2.set_text(sym);
            }
            None => {
                wx_temp2.set_text("–");
                wx_sym2.set_text("⛅");
            }
        }
        gtk::glib::ControlFlow::Continue
    }));

    let _ = wx;

    // Right-click: the bar's own menu — Start, quick settings, the home panel, settings, quit.
    let menu_pop = gtk::Popover::new();
    let list = gtk::Box::new(gtk::Orientation::Vertical, 2);
    list.add_css_class("panel");
    list.set_size_request(200, -1);
    let entries: [(&str, u8); 5] = [
        ("⌂ Home panel", 0),
        ("⚡ Quick settings", 1),
        ("⊞ Start", 2),
        ("⚙ Settings…", 3),
        ("⏻ Quit", 4),
    ];
    for (lbl, act) in entries {
        let b = gtk::Button::with_label(lbl);
        b.add_css_class("row");
        let app_b = app.clone();
        let sheet_b = sheet.clone();
        b.connect_clicked(move |_| match act {
            0 => panel::show(sheet_b.clone(), false),
            1 => quick::show(sheet_b.clone()),
            2 => start::show(sheet_b.clone()),
            3 => settings::show(sheet_b.clone()),
            _ => app_b.quit(),
        });
        list.append(&b);
    }
    menu_pop.set_child(Some(&list));
    menu_pop.set_parent(&win);
    let right_click = gtk::GestureClick::new();
    right_click.set_button(3);
    let pop2 = menu_pop.clone();
    right_click.connect_pressed(move |_, x, y, _| {
        let rect = gtk::gdk::Rectangle::new(x as i32, y as i32, 1, 1);
        pop2.set_pointing_to(Some(&rect));
        pop2.popup();
    });
    win.add_controller(right_click);

    win.present();
}