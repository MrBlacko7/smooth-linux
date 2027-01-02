//! Start and search: the panel the Windows key opens — the search field, the pinned grid, the
//! recent things, all apps as tiles, and the avatar with the settings, night light and power at
//! the bottom, laid out like the upstream Start screenshot.

use gtk::prelude::*;
use smooth_core::config::Config;

use crate::{panel, quick, settings, sys};

fn smooth_dir() -> std::path::PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/root".to_string());
    let p = std::path::Path::new(&home).join(".config/smooth");
    let _ = std::fs::create_dir_all(&p);
    p
}

fn load_recent() -> Vec<String> {
    std::fs::read_to_string(smooth_dir().join("recent.txt"))
        .map(|t| t.lines().filter(|l| !l.trim().is_empty()).map(|l| l.trim().to_string()).collect())
        .unwrap_or_default()
}

fn push_recent(id: &str) {
    let mut v = load_recent();
    v.retain(|x| x != id);
    v.insert(0, id.to_string());
    v.truncate(8);
    let _ = std::fs::write(smooth_dir().join("recent.txt"), v.join("\n"));
}

/// An app tile: the icon over the name, the way Start shows them.
fn app_tile(info: &gtk::gio::AppInfo, name: &str) -> gtk::Box {
    let tile = gtk::Box::new(gtk::Orientation::Vertical, 4);
    tile.set_size_request(72, 72);
    let img = match info.icon() {
        Some(icon) => gtk::Image::from_gicon(&icon),
        None => gtk::Image::from_icon_name("application-x-executable"),
    };
    img.set_pixel_size(32);
    let lbl = gtk::Label::new(Some(name));
    lbl.add_css_class("island-dim");
    lbl.set_lines(1);
    lbl.set_ellipsize(gtk::pango::EllipsizeMode::End);
    tile.append(&img);
    tile.append(&lbl);
    tile
}

pub fn show(sheet: String) {
    let cfg = Config::load(&crate::config_path());

    let win = gtk::Window::builder()
        .title("Smooth")
        .build();
    win.set_decorated(false);
    crate::drag::make_draggable(&win, &crate::drag::grab_handle());
    win.set_default_size(620, 560);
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

    let scroll = gtk::ScrolledWindow::new();
    scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    let root = gtk::Box::new(gtk::Orientation::Vertical, 10);
    root.set_margin_top(14);
    root.set_margin_bottom(10);
    root.set_margin_start(16);
    root.set_margin_end(16);
    scroll.set_child(Some(&root));
    win.set_child(Some(&scroll));

    // The search field across the top.
    let search = gtk::Entry::new();
    search.set_placeholder_text(Some("Search apps, files and the web"));
    root.append(&search);

    let title = |root: &gtk::Box, t: &str| {
        let l = gtk::Label::new(Some(t));
        l.add_css_class("panel-title");
        l.set_halign(gtk::Align::Start);
        l.set_margin_top(4);
        root.append(&l);
    };

    // Pinned: the shell's favourites, as icon tiles in a row.
    let all = gtk::gio::AppInfo::all();
    let by_id = |id: &str| {
        all.iter()
            .find(|i| i.id().as_deref() == Some(id))
    };
    title(&root, "Pinned");
    let pinned_grid = gtk::FlowBox::new();
    pinned_grid.set_selection_mode(gtk::SelectionMode::None);
    pinned_grid.set_max_children_per_line(10);
    pinned_grid.set_column_spacing(8);
    for id in sys::favorite_apps().into_iter().take(10) {
        if let Some(info) = by_id(&id) {
            let name = info.name().to_string();
            let tile = app_tile(&info, &name);
            let btn = gtk::Button::new();
            btn.set_child(Some(&tile));
            btn.add_css_class("flat");
            let id2 = id.clone();
            let w = win.clone();
            btn.connect_clicked(move |_| {
                push_recent(&id2);
                sys::launch(&id2);
                w.close();
            });
            pinned_grid.insert(&btn, -1);
        }
    }
    root.append(&pinned_grid);

    // Recent: what was launched from here last.
    title(&root, "Recent");
    let recent_grid = gtk::FlowBox::new();
    recent_grid.set_selection_mode(gtk::SelectionMode::None);
    recent_grid.set_max_children_per_line(10);
    recent_grid.set_column_spacing(8);
    let rebuild_recent = {
        let g = recent_grid.clone();
        let all2 = all.clone();
        let held: std::rc::Rc<std::cell::RefCell<Vec<gtk::Button>>> =
            std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let held2 = held.clone();
        let w = win.clone();
        std::rc::Rc::new(move || {
            for c in held2.borrow_mut().drain(..) {
                g.remove(&c);
            }
            for id in load_recent().into_iter().take(6) {
                let Some(info) = all2
                    .iter()
                    .find(|i| i.id().as_deref() == Some(id.as_str()))
                    .cloned()
                else {
                    continue;
                };
                let name = info.name().to_string();
                let tile = app_tile(&info, &name);
                let btn = gtk::Button::new();
                btn.set_child(Some(&tile));
                btn.add_css_class("flat");
                let id2 = id.clone();
                let w2 = w.clone();
                btn.connect_clicked(move |_| {
                    push_recent(&id2);
                    sys::launch(&id2);
                    w2.close();
                });
                g.insert(&btn, -1);
                held2.borrow_mut().push(btn);
            }
        })
    };
    rebuild_recent();
    root.append(&recent_grid);

    // All apps, as tiles; the search field filters them as you type.
    title(&root, "All apps");
    let flow = gtk::FlowBox::new();
    flow.set_selection_mode(gtk::SelectionMode::None);
    flow.set_max_children_per_line(10);
    flow.set_column_spacing(8);
    flow.set_row_spacing(8);
    let fill = {
        let flow = flow.clone();
        let all2 = all.clone();
        let hidden = cfg.search.hidden.clone();
        let w = win.clone();
        let held: std::rc::Rc<std::cell::RefCell<Vec<gtk::Button>>> =
            std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let held2 = held.clone();
        std::rc::Rc::new(move |q: &str| {
            for c in held2.borrow_mut().drain(..) {
                flow.remove(&c);
            }
            let q = q.trim().to_lowercase();
            for info in all2.iter() {
                let Some(id) = info.id() else { continue };
                if !id.ends_with(".desktop") || hidden.iter().any(|h| h == &id) {
                    continue;
                }
                let name = info.name().to_string();
                if !q.is_empty() && !name.to_lowercase().contains(&q) {
                    continue;
                }
                let tile = app_tile(&info, &name);
                let btn = gtk::Button::new();
                btn.set_child(Some(&tile));
                btn.add_css_class("flat");
                let id2 = id.clone();
                let w2 = w.clone();
                btn.connect_clicked(move |_| {
                    push_recent(&id2);
                    sys::launch(&id2);
                    w2.close();
                });
                flow.insert(&btn, -1);
                held2.borrow_mut().push(btn);
            }
        })
    };
    fill("");
    root.append(&flow);

    let fill2 = fill.clone();
    search.connect_changed(move |e| {
        let t = e.text().to_string();
        fill2(&t);
    });

    // Enter: the first app that matches, or the web with the chosen engine.
    let w = win.clone();
    let cfg_web = cfg.search.clone();
    search.connect_activate(move |e| {
        let q = e.text().to_string();
        if q.trim().is_empty() {
            return;
        }
        let lower = q.to_lowercase();
        if let Some(info) = gtk::gio::AppInfo::all()
            .into_iter()
            .find(|i| i.name().to_lowercase().contains(&lower))
        {
            if let Some(id) = info.id() {
                push_recent(&id);
                sys::launch(&id);
                w.close();
                return;
            }
        }
        let (_name, url) = cfg_web.web(&q);
        if sys::open_url(&url) {
            w.close();
        }
    });

    // The footer: the avatar, and the settings, night light and power.
    let foot = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    foot.set_margin_top(6);
    let name = if cfg.general.name.trim().is_empty() {
        std::env::var("USER").unwrap_or_else(|_| "You".to_string())
    } else {
        cfg.general.name.trim().to_string()
    };
    let initials: String = name
        .split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase();
    let avatar = gtk::Label::new(Some(&initials));
    avatar.add_css_class("avatar");
    let who = gtk::Label::new(Some(&name));
    who.set_hexpand(true);
    who.set_halign(gtk::Align::Start);
    foot.append(&avatar);
    foot.append(&who);

    let gear = gtk::Button::with_label("⚙");
    gear.add_css_class("flat");
    gear.set_tooltip_text(Some("Smooth settings"));
    let sheet_g = sheet.clone();
    gear.connect_clicked(move |_| settings::show(sheet_g.clone()));
    foot.append(&gear);

    let moon = gtk::Button::with_label("☾");
    moon.add_css_class("flat");
    moon.set_tooltip_text(Some("Night light"));
    moon.connect_clicked(|_| {
        sys::set_night_light(!sys::night_light());
    });
    foot.append(&moon);

    let home_btn = gtk::Button::with_label("⌂");
    home_btn.add_css_class("flat");
    home_btn.set_tooltip_text(Some("Home panel"));
    let sheet_h = sheet.clone();
    home_btn.connect_clicked(move |_| panel::show(sheet_h.clone(), false));
    foot.append(&home_btn);

    let quick_btn = gtk::Button::with_label("⚡");
    quick_btn.add_css_class("flat");
    quick_btn.set_tooltip_text(Some("Quick settings"));
    let sheet_q = sheet.clone();
    quick_btn.connect_clicked(move |_| quick::show(sheet_q.clone()));
    foot.append(&quick_btn);

    let power_btn = gtk::Button::with_label("⏻");
    power_btn.add_css_class("flat");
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
            let _ = std::process::Command::new(&a[0]).args(&a[1..]).spawn();
        });
        menu.append(&b);
    }
    pop.set_child(Some(&menu));
    pop.set_parent(&power_btn);
    let pop2 = pop.clone();
    power_btn.connect_clicked(move |_| pop2.popup());
    foot.append(&power_btn);
    root.append(&foot);

    win.present();
    search.grab_focus();
    let loop_ = gtk::glib::MainLoop::new(None, false);
    let l2 = loop_.clone();
    win.connect_destroy(move |_| l2.quit());
    loop_.run();
}