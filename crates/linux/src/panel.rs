//! The home panel: what the pill grows into — player, stash, to-do and calendar, laid out
//! like the home panel in the Smooth screenshots (greeting and clock above, player card,
//! timer chips, tabs, month grid).

use std::cell::RefCell;
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use gtk::prelude::*;

use chrono::Datelike;

/// The running timer, shared with the bar's pill: the moment it ends.
pub static TIMER: std::sync::Mutex<Option<Instant>> = std::sync::Mutex::new(None);

fn cap(args: &[&str]) -> String {
    let out = Command::new(args[0])
        .args(&args[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output();
    match out {
        Ok(o) => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        Err(_) => String::new(),
    }
}

fn fire(args: &[&str]) {
    let _ = Command::new(args[0])
        .args(&args[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

fn copy_text(s: &str) {
    // The platform layer picks wl-copy or xclip, so the stash works on X11 too.
    crate::sys::clipboard_write(s);
}

fn smooth_dir() -> std::path::PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/root".to_string());
    let p = std::path::Path::new(&home).join(".config/smooth");
    let _ = std::fs::create_dir_all(&p);
    p
}

fn epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn age(t: u64) -> String {
    let s = epoch().saturating_sub(t);
    if s < 60 {
        "now".to_string()
    } else if s < 3600 {
        format!("{} min", s / 60)
    } else if s < 86_400 {
        format!("{} h", s / 3600)
    } else {
        format!("{} d", s / 86_400)
    }
}

fn icon_for(s: &str) -> &'static str {
    if s.starts_with("http://") || s.starts_with("https://") {
        "🔗"
    } else if s.starts_with('#') && s.len() == 7 && s[1..].chars().all(|c| c.is_ascii_hexdigit()) {
        "🎨"
    } else if std::path::Path::new(s).exists() {
        "📁"
    } else {
        "Aa"
    }
}

fn short(s: &str, n: usize) -> String {
    s.chars().take(n).collect::<String>().trim_end().to_string()
}

/// Seconds as `1:23`, the way the player's progress says it.
fn mss(s: f64) -> String {
    let s = s.max(0.0) as i64;
    format!("{}:{:02}", s / 60, s % 60)
}

/// One copied thing: when, what, kept for good.
#[derive(Clone)]
struct Entry {
    t: u64,
    s: String,
    kept: bool,
}

fn load_stash() -> Vec<Entry> {
    std::fs::read_to_string(smooth_dir().join("stash.tsv"))
        .map(|text| {
            text.lines()
                .filter_map(|l| {
                    let mut f = l.splitn(3, '\t');
                    let t = f.next()?.parse().ok()?;
                    let kept = f.next()? == "1";
                    let s = f.next()?.to_string();
                    Some(Entry { t, s, kept })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn save_stash(v: &[Entry]) {
    let text: String = v
        .iter()
        .map(|e| {
            format!(
                "{}\t{}\t{}\n",
                e.t,
                if e.kept { 1 } else { 0 },
                e.s.replace('\t', " ").replace('\n', " ")
            )
        })
        .collect();
    let _ = std::fs::write(smooth_dir().join("stash.tsv"), text);
}

#[derive(Clone)]
struct Todo {
    text: String,
    done: bool,
}

fn load_todo() -> Vec<Todo> {
    std::fs::read_to_string(smooth_dir().join("todo.tsv"))
        .map(|text| {
            text.lines()
                .filter_map(|l| {
                    let (done, rest) = l.split_once('\t')?;
                    Some(Todo {
                        text: rest.to_string(),
                        done: done == "1",
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn save_todo(v: &[Todo]) {
    let text: String = v
        .iter()
        .map(|t| format!("{}\t{}\n", if t.done { 1 } else { 0 }, t.text))
        .collect();
    let _ = std::fs::write(smooth_dir().join("todo.tsv"), text);
}

/// One thing on the day: `2026-05-14`, the hour when it has one, and what it is.
#[derive(Clone)]
struct Event {
    day: String,
    time: String,
    title: String,
}

fn load_events() -> Vec<Event> {
    std::fs::read_to_string(smooth_dir().join("events.tsv"))
        .map(|text| {
            text.lines()
                .filter_map(|l| {
                    let mut f = l.splitn(3, '\t');
                    let day = f.next()?.to_string();
                    let time = f.next()?.to_string();
                    let title = f.next()?.to_string();
                    Some(Event { day, time, title })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn save_events(v: &[Event]) {
    let text: String = v
        .iter()
        .map(|e| {
            format!(
                "{}\t{}\t{}\n",
                e.day,
                e.time,
                e.title.replace('\t', " ").replace('\n', " ")
            )
        })
        .collect();
    let _ = std::fs::write(smooth_dir().join("events.tsv"), text);
}

/// Split a typed line into the time it carries and the rest: `lunch 13:00` is 13:00 and lunch.
fn split_time(s: &str) -> (String, String) {
    let mut time = String::new();
    let mut rest = String::new();
    for w in s.split_whitespace() {
        if time.is_empty() && w.len() >= 4 {
            let (h, m) = w.split_once(':').unwrap_or(("", ""));
            if !h.is_empty() && !m.is_empty()
                && h.chars().all(|c| c.is_ascii_digit())
                && m.chars().all(|c| c.is_ascii_digit())
                && h.len() <= 2
                && m.len() == 2
            {
                time = format!("{h}:{m}");
                continue;
            }
        }
        if !rest.is_empty() {
            rest.push(' ');
        }
        rest.push_str(w);
    }
    (time, rest)
}

/// Whether a stash entry answers to the search: empty matches everything,
/// otherwise a case-insensitive substring.
fn matches_q(s: &str, q: &str) -> bool {
    let q = q.trim();
    q.is_empty() || s.to_lowercase().contains(&q.to_lowercase())
}

fn clear_box(b: &gtk::Box, held: &Rc<RefCell<Vec<gtk::Widget>>>) {
    for w in held.borrow_mut().drain(..) {
        b.remove(&w);
    }
}

/// Open the home panel. `clip_first` selects the stash tab, the way Win+V does.
pub fn show(sheet: String, clip_first: bool) {
    let win = gtk::Window::builder()
        .title("Smooth")
        .build();
    win.set_decorated(false);
    crate::drag::make_draggable(&win, &crate::drag::grab_handle());
    win.set_default_size(430, 640);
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
    root.set_margin_top(12);
    root.set_margin_bottom(12);
    root.set_margin_start(12);
    root.set_margin_end(12);
    scroll.set_child(Some(&root));
    win.set_child(Some(&scroll));

    // Header: greeting and date on the left, live clock on the right, as in the screenshot.
    let head = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let left = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let h: u32 = chrono::Local::now().format("%H").to_string().parse().unwrap_or(12);
    let greet = if h < 12 {
        "Good morning"
    } else if h < 18 {
        "Good afternoon"
    } else {
        "Good evening"
    };
    let name = std::env::var("USER").unwrap_or_else(|_| "there".to_string());
    let g = gtk::Label::new(Some(&format!("{greet}, {name}")));
    g.set_halign(gtk::Align::Start);
    let date = gtk::Label::new(Some(&chrono::Local::now().format("%A, %d %B").to_string()));
    date.add_css_class("island-dim");
    date.set_halign(gtk::Align::Start);
    left.append(&g);
    left.append(&date);
    let clock = gtk::Label::new(None);
    clock.add_css_class("clock");
    clock.set_halign(gtk::Align::End);
    clock.set_hexpand(true);
    let c2 = clock.clone();
    std::mem::forget(gtk::glib::timeout_add_seconds_local(1, move || {
        c2.set_text(&chrono::Local::now().format("%H:%M").to_string());
        gtk::glib::ControlFlow::Continue
    }));
    head.append(&left);
    head.append(&clock);
    root.append(&head);

    // Player card: album art, title, artist, transport — driven by playerctl, the MPRIS
    // stand-in for the Windows media sessions.
    let card = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    card.add_css_class("card");
    let art = gtk::Label::new(Some("♪"));
    art.add_css_class("art");
    let pv = gtk::Box::new(gtk::Orientation::Vertical, 2);
    let pt = gtk::Label::new(Some("Nothing playing"));
    pt.set_halign(gtk::Align::Start);
    let pa = gtk::Label::new(Some(""));
    pa.add_css_class("island-dim");
    pa.set_halign(gtk::Align::Start);
    let ctl = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    for (lbl, arg) in [("⏮", "previous"), ("▶", "play-pause"), ("⏭", "next")] {
        let b = gtk::Button::with_label(lbl);
        b.add_css_class("flat");
        let a = arg.to_string();
        b.connect_clicked(move |_| {
            fire(&["playerctl", &a]);
        });
        ctl.append(&b);
    }
    pv.append(&pt);
    pv.append(&pa);
    pv.append(&ctl);

    // Progress: where the track is and where it ends, with a seek bar between them.
    let prow = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let p_now = gtk::Label::new(Some("0:00"));
    p_now.add_css_class("island-dim");
    let seek = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 1000.0, 1.0);
    seek.set_draw_value(false);
    seek.set_hexpand(true);
    seek.add_css_class("progress");
    let p_end = gtk::Label::new(Some("0:00"));
    p_end.add_css_class("island-dim");
    prow.append(&p_now);
    prow.append(&seek);
    prow.append(&p_end);
    pv.append(&prow);

    let seeking = Rc::new(std::cell::Cell::new(false));
    let seeking2 = seeking.clone();
    seek.connect_value_changed(move |s| {
        if seeking2.get() {
            return;
        }
        let len = cap(&["playerctl", "metadata", "--format", "{{mpris:length}}"])
            .parse::<f64>()
            .unwrap_or(0.0);
        if len > 0.0 {
            let secs = s.value() / 1000.0 * len;
            fire(&["playerctl", "position", &format!("{secs:.1}")]);
        }
    });

    card.append(&art);
    card.append(&pv);
    root.append(&card);
    let (pt2, pa2) = (pt.clone(), pa.clone());
    let (pn2, pe2, sk2) = (p_now.clone(), p_end.clone(), seek.clone());
    std::mem::forget(gtk::glib::timeout_add_seconds_local(1, move || {
        let st = cap(&["playerctl", "status"]);
        if st == "Playing" || st == "Paused" {
            let m = cap(&["playerctl", "metadata", "--format", "{{title}}\t{{artist}}"]);
            let mut f = m.splitn(2, '\t');
            let t = f.next().unwrap_or("").to_string();
            let a = f.next().unwrap_or("").to_string();
            pt2.set_text(if t.is_empty() { "Unknown track" } else { &t });
            pa2.set_text(&a);
        }
        let len_us = cap(&["playerctl", "metadata", "--format", "{{mpris:length}}"])
            .parse::<i64>()
            .unwrap_or(0);
        let len = len_us as f64 / 1_000_000.0;
        let pos = cap(&["playerctl", "position"])
            .parse::<f64>()
            .unwrap_or(0.0);
        pn2.set_text(&mss(pos));
        pe2.set_text(&mss(len));
        if len > 0.0 {
            seeking.set(true);
            sk2.set_value((pos / len * 1000.0).clamp(0.0, 1000.0));
            seeking.set(false);
        }
        gtk::glib::ControlFlow::Continue
    }));

    // Timer chips, like the 5 min / 15 min / Focus 25 chips above the tabs.
    let chips = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    for (lbl, secs) in [("5 min", 300u64), ("15 min", 900), ("Focus 25", 1500)] {
        let b = gtk::Button::with_label(lbl);
        b.add_css_class("chip");
        b.connect_clicked(move |_| {
            *TIMER.lock().unwrap() = Some(Instant::now() + Duration::from_secs(secs));
        });
        chips.append(&b);
    }
    root.append(&chips);

    // Tabs: Stash, To-do, Notifications — chips with the to-do count on them, the way the
    // screenshot shows them.
    let stack = gtk::Stack::new();
    let tabs = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let tab_stash = gtk::Button::with_label("Stash");
    let tab_todo = gtk::Button::with_label("To do");
    let tab_notif = gtk::Button::with_label("Notifications");
    for (b, name) in [
        (tab_stash.clone(), "stash"),
        (tab_todo.clone(), "todo"),
        (tab_notif.clone(), "notif"),
    ] {
        b.add_css_class("chip");
        let s = stack.clone();
        let n = name.to_string();
        b.connect_clicked(move |_| {
            s.set_visible_child_name(&n);
        });
        tabs.append(&b);
    }
    root.append(&tabs);

    // Stash: what you copied, kept first, then recent; click to copy again, star to keep,
    // type to narrow it — the Win+V list.
    let stash_page = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let search = gtk::Entry::new();
    search.set_hexpand(true);
    search.set_placeholder_text(Some("Search what you copied"));
    let clear_all = gtk::Button::with_label("Clear all");
    clear_all.add_css_class("flat");
    let search_row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    search_row.append(&search);
    search_row.append(&clear_all);
    stash_page.append(&search_row);
    let kept_lbl = gtk::Label::new(Some("Kept"));
    kept_lbl.add_css_class("panel-title");
    kept_lbl.set_halign(gtk::Align::Start);
    let kept_box = gtk::Box::new(gtk::Orientation::Vertical, 2);
    let recent_lbl = gtk::Label::new(Some("Recent"));
    recent_lbl.add_css_class("panel-title");
    recent_lbl.set_halign(gtk::Align::Start);
    let recent_box = gtk::Box::new(gtk::Orientation::Vertical, 2);
    stash_page.append(&kept_lbl);
    stash_page.append(&kept_box);
    stash_page.append(&recent_lbl);
    stash_page.append(&recent_box);
    let kept_held: Rc<RefCell<Vec<gtk::Widget>>> = Rc::new(RefCell::new(Vec::new()));
    let recent_held: Rc<RefCell<Vec<gtk::Widget>>> = Rc::new(RefCell::new(Vec::new()));
    let rebuild_slot: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(None));
    let rebuild = {
        let (kb, rb) = (kept_box.clone(), recent_box.clone());
        let (kh, rh) = (kept_held.clone(), recent_held.clone());
        let slot = rebuild_slot.clone();
        let q = search.clone();
        Rc::new(move || {
            clear_box(&kb, &kh);
            clear_box(&rb, &rh);
            let query = q.text().to_string();
            for e in load_stash().iter().filter(|e| matches_q(&e.s, &query)).take(50) {
                let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
                row.add_css_class("row");
                let icon = gtk::Label::new(Some(icon_for(&e.s)));
                let txt = gtk::Label::new(Some(&short(&e.s, 42)));
                txt.set_hexpand(true);
                txt.set_halign(gtk::Align::Start);
                txt.set_ellipsize(gtk::pango::EllipsizeMode::End);
                let ag = gtk::Label::new(Some(&age(e.t)));
                ag.add_css_class("island-dim");
                let copy = gtk::Button::with_label("⧉");
                copy.add_css_class("flat");
                let s2 = e.s.clone();
                copy.connect_clicked(move |_| copy_text(&s2));
                let pin = gtk::Button::with_label(if e.kept { "★" } else { "☆" });
                pin.add_css_class("flat");
                let ps = e.s.clone();
                let slot2 = slot.clone();
                pin.connect_clicked(move |_| {
                    let mut v = load_stash();
                    if let Some(e) = v.iter_mut().find(|e| e.s == ps) {
                        e.kept = !e.kept;
                    }
                    save_stash(&v);
                    if let Some(f) = slot2.borrow().as_ref() {
                        f();
                    }
                });
                let del = gtk::Button::with_label("×");
                del.add_css_class("flat");
                let ds = e.s.clone();
                let slot3 = slot.clone();
                del.connect_clicked(move |_| {
                    let mut v = load_stash();
                    v.retain(|e| e.s != ds);
                    save_stash(&v);
                    if let Some(f) = slot3.borrow().as_ref() {
                        f();
                    }
                });
                row.append(&icon);
                row.append(&txt);
                row.append(&ag);
                row.append(&copy);
                row.append(&pin);
                row.append(&del);
                // Clicking a row copies it back, the way Win+V puts it where you were typing.
                let click_s = e.s.clone();
                let click = gtk::GestureClick::new();
                click.connect_pressed(move |_, _, _, _| copy_text(&click_s));
                row.add_controller(click);
                let held = if e.kept { &kh } else { &rh };
                let target = if e.kept { &kb } else { &rb };
                target.append(&row);
                held.borrow_mut().push(row.into());
            }
        })
    };
    *rebuild_slot.borrow_mut() = Some(rebuild.clone());
    rebuild();

    // Typing narrows the list; Clear all empties it, the way Win+V does.
    let rb_search = rebuild.clone();
    search.connect_changed(move |_| rb_search());
    let rb_clear = rebuild.clone();
    clear_all.connect_clicked(move |_| {
        save_stash(&[]);
        rb_clear();
    });

    // To-do: tick to finish, type and add.
    let todo_page = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let todo_box = gtk::Box::new(gtk::Orientation::Vertical, 2);
    let todo_held: Rc<RefCell<Vec<gtk::Widget>>> = Rc::new(RefCell::new(Vec::new()));
    let entry = gtk::Entry::new();
    entry.set_hexpand(true);
    entry.set_placeholder_text(Some("Add a to-do"));
    let add = gtk::Button::with_label("+ Add");
    add.add_css_class("suggested");
    let add_row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    add_row.append(&entry);
    add_row.append(&add);
    todo_page.append(&todo_box);
    todo_page.append(&add_row);
    let rebuild_todo = {
        let tb = todo_box.clone();
        let th = todo_held.clone();
        let en = entry.clone();
        let tab2 = tab_todo.clone();
        Rc::new(move || {
            clear_box(&tb, &th);
            let all = load_todo();
            tab2.set_label(&format!("To do {}", all.len()));
            for (i, t) in all.iter().enumerate() {
                let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
                row.add_css_class("row");
                let check = gtk::CheckButton::new();
                check.set_active(t.done);
                let lbl = gtk::Label::new(Some(&t.text));
                lbl.set_hexpand(true);
                lbl.set_halign(gtk::Align::Start);
                if t.done {
                    lbl.add_css_class("island-dim");
                }
                let cb2 = check.clone();
                check.connect_toggled(move |_| {
                    let mut v = load_todo();
                    if let Some(t) = v.get_mut(i) {
                        t.done = cb2.is_active();
                    }
                    save_todo(&v);
                });
                row.append(&check);
                row.append(&lbl);
                tb.append(&row);
                th.borrow_mut().push(row.into());
            }
            let _ = &en;
        })
    };
    let rb_todo = rebuild_todo.clone();
    let en2 = entry.clone();
    let do_add = std::rc::Rc::new(move || {
        let t = en2.text().to_string();
        if t.trim().is_empty() {
            return;
        }
        let mut v = load_todo();
        v.push(Todo { text: t, done: false });
        save_todo(&v);
        en2.set_text("");
        rb_todo();
    });
    let do_add2 = do_add.clone();
    add.connect_clicked(move |_| do_add2());
    let do_add3 = do_add.clone();
    entry.connect_activate(move |_| do_add3());
    rebuild_todo();

    // Notifications: the empty state until something lands.
    let notif_page = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let nl = gtk::Label::new(Some("Nothing to show"));
    nl.set_halign(gtk::Align::Start);
    let ns = gtk::Label::new(Some("Notifications from the system land here."));
    ns.add_css_class("island-dim");
    ns.set_halign(gtk::Align::Start);
    notif_page.append(&nl);
    notif_page.append(&ns);

    // Calendar: the month grid with today in the accent colour, arrows to change month.
    let cal_box = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let cal_head = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let prev = gtk::Button::with_label("‹");
    prev.add_css_class("flat");
    let next = gtk::Button::with_label("›");
    next.add_css_class("flat");
    let month_lbl = gtk::Label::new(None);
    month_lbl.add_css_class("panel-title");
    month_lbl.set_hexpand(true);
    month_lbl.set_halign(gtk::Align::Center);
    cal_head.append(&prev);
    cal_head.append(&month_lbl);
    cal_head.append(&next);
    cal_box.append(&cal_head);
    let grid = gtk::Grid::new();
    grid.set_row_spacing(2);
    grid.set_column_spacing(2);
    cal_box.append(&grid);
    let grid_held: Rc<RefCell<Vec<gtk::Widget>>> = Rc::new(RefCell::new(Vec::new()));
    let month = Rc::new(RefCell::new(chrono::Local::now().date_naive()));
    let selected = Rc::new(RefCell::new(chrono::Local::now().date_naive()));
    let rebuild_events_slot: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(None));
    let rebuild_cal = {
        let g = grid.clone();
        let ml = month_lbl.clone();
        let m = month.clone();
        let sel = selected.clone();
        let ev_slot = rebuild_events_slot.clone();
        let gh = grid_held.clone();
        Rc::new(move || {
            clear_grid(&g, &gh);
            let first = *m.borrow();
            ml.set_text(&first.format("%B %Y").to_string());
            let today = chrono::Local::now().date_naive();
            let chosen = *sel.borrow();
            for (i, wd) in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"].iter().enumerate() {
                let l = gtk::Label::new(Some(wd));
                l.add_css_class("island-dim");
                g.attach(&l, i as i32, 0, 1, 1);
                gh.borrow_mut().push(l.into());
            }
            let lead = first.weekday().num_days_from_monday() as i32;
            let days = first
                .checked_add_months(chrono::Months::new(1))
                .map(|n| n.signed_duration_since(first).num_days())
                .unwrap_or(30);
            for n in 1..=days {
                let idx = lead + n as i32 - 1;
                let date = first.checked_add_signed(chrono::Duration::days((n - 1) as i64));
                let btn = gtk::Button::with_label(&n.to_string());
                btn.add_css_class("cal-day");
                if date == Some(today) {
                    btn.add_css_class("cal-today");
                }
                if date == Some(chosen) {
                    btn.add_css_class("cal-selected");
                }
                if let Some(d) = date {
                    let sel2 = sel.clone();
                    let ev = ev_slot.clone();
                    btn.connect_clicked(move |_| {
                        *sel2.borrow_mut() = d;
                        if let Some(f) = ev.borrow().as_ref() {
                            f();
                        }
                    });
                }
                g.attach(&btn, idx % 7, 1 + idx / 7, 1, 1);
                gh.borrow_mut().push(btn.into());
            }
        })
    };
    let rb4 = rebuild_cal.clone();
    let m_prev = month.clone();
    prev.connect_clicked(move |_| {
        let mut m = m_prev.borrow_mut();
        let p = if m.month() == 1 {
            chrono::NaiveDate::from_ymd_opt(m.year() - 1, 12, 1)
        } else {
            chrono::NaiveDate::from_ymd_opt(m.year(), m.month() - 1, 1)
        };
        if let Some(p) = p {
            *m = p;
        }
        rb4();
    });
    let rb5 = rebuild_cal.clone();
    let m_next = month.clone();
    next.connect_clicked(move |_| {
        let mut m = m_next.borrow_mut();
        let n = if m.month() == 12 {
            chrono::NaiveDate::from_ymd_opt(m.year() + 1, 1, 1)
        } else {
            chrono::NaiveDate::from_ymd_opt(m.year(), m.month() + 1, 1)
        };
        if let Some(n) = n {
            *m = n;
        }
        rb5();
    });
    rebuild_cal();
    root.append(&cal_box);

    // Today's events under the month, the way the screenshot lists them, and the field that
    // adds to today — a time in the words is read out of the line.
    let ev_box = gtk::Box::new(gtk::Orientation::Vertical, 2);
    let ev_held: Rc<RefCell<Vec<gtk::Widget>>> = Rc::new(RefCell::new(Vec::new()));
    root.append(&ev_box);
    let ev_entry = gtk::Entry::new();
    ev_entry.set_hexpand(true);
    ev_entry.set_placeholder_text(Some("Add to today: lunch 13:00"));
    let ev_add = gtk::Button::with_label("+");
    ev_add.add_css_class("suggested");
    let ev_row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    ev_row.append(&ev_entry);
    ev_row.append(&ev_add);
    root.append(&ev_row);
    let rebuild_events = {
        let eb = ev_box.clone();
        let eh = ev_held.clone();
        let sel = selected.clone();
        let slot: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(None));
        let slot2 = slot.clone();
        let closure = Rc::new(move || {
            clear_box(&eb, &eh);
            let today = sel.borrow().format("%Y-%m-%d").to_string();
            let all = load_events();
            let mut todays: Vec<&Event> = all.iter().filter(|e| e.day == today).collect();
            todays.sort_by(|a, b| a.time.cmp(&b.time));
            for e in todays {
                let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
                row.add_css_class("row");
                let when = gtk::Label::new(Some(if e.time.is_empty() {
                    "—"
                } else {
                    &e.time
                }));
                when.add_css_class("event-time");
                let title = gtk::Label::new(Some(&e.title));
                title.set_hexpand(true);
                title.set_halign(gtk::Align::Start);
                let del = gtk::Button::with_label("×");
                del.add_css_class("flat");
                let t2 = e.title.clone();
                let sel3 = sel.clone();
                let slot3 = slot2.clone();
                del.connect_clicked(move |_| {
                    let today = sel3.borrow().format("%Y-%m-%d").to_string();
                    let mut v = load_events();
                    v.retain(|x| !(x.day == today && x.title == t2));
                    save_events(&v);
                    if let Some(f) = slot3.borrow().as_ref() {
                        f();
                    }
                });
                row.append(&when);
                row.append(&title);
                row.append(&del);
                eb.append(&row);
                eh.borrow_mut().push(row.into());
            }
        });
        *slot.borrow_mut() = Some(closure.clone());
        *rebuild_events_slot.borrow_mut() = Some(closure.clone());
        closure
    };
    let rb_ev = rebuild_events.clone();
    let ev2 = ev_entry.clone();
    let sel2 = selected.clone();
    let add_ev = move || {
        let text = ev2.text().to_string();
        if text.trim().is_empty() {
            return;
        }
        let (time, title) = split_time(&text);
        if title.trim().is_empty() {
            return;
        }
        let mut v = load_events();
        v.push(Event {
            day: sel2.borrow().format("%Y-%m-%d").to_string(),
            time,
            title,
        });
        save_events(&v);
        ev2.set_text("");
        rb_ev();
    };
    let add_ev2 = add_ev.clone();
    ev_add.connect_clicked(move |_| add_ev2());
    let add_ev3 = add_ev.clone();
    ev_entry.connect_activate(move |_| add_ev3());
    rebuild_events();

    stack.add_titled(&stash_page, Some("stash"), "Stash");
    stack.add_titled(&todo_page, Some("todo"), "To-do");
    stack.add_titled(&notif_page, Some("notif"), "Notifications");
    stack.set_visible_child_name(if clip_first { "stash" } else { "stash" });

    // The clipboard poller: what you copy lands in the stash, like the Windows clipboard chain.
    let rebuild2 = rebuild.clone();
    let last = Rc::new(RefCell::new(String::new()));
    let last2 = last.clone();
    std::mem::forget(gtk::glib::timeout_add_seconds_local(2, move || {
        let now = crate::sys::clipboard_read().unwrap_or_default();
        if !now.is_empty() && now != *last2.borrow() {
            *last2.borrow_mut() = now.clone();
            let mut v = load_stash();
            if v.first().map(|e| e.s != now).unwrap_or(true) {
                v.insert(0, Entry { t: epoch(), s: now, kept: false });
                v.truncate(50);
                save_stash(&v);
            }
            rebuild2();
        }
        gtk::glib::ControlFlow::Continue
    }));

    win.present();
    let loop_ = gtk::glib::MainLoop::new(None, false);
    let l2 = loop_.clone();
    win.connect_destroy(move |_| l2.quit());
    loop_.run();
}

fn clear_grid(g: &gtk::Grid, held: &Rc<RefCell<Vec<gtk::Widget>>>) {
    for w in held.borrow_mut().drain(..) {
        g.remove(&w);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_narrows_the_stash() {
        assert!(matches_q("hello world", ""));
        assert!(matches_q("hello world", "   "));
        assert!(matches_q("hello world", "WORLD"));
        assert!(matches_q("hello world", "lo wo"));
        assert!(!matches_q("hello world", "zebra"));
        assert!(matches_q("https://smooth.test/a", "https"));
    }

    #[test]
    fn split_time_pulls_the_clock_out_of_the_line() {
        assert_eq!(
            split_time("lunch 13:00"),
            ("13:00".to_string(), "lunch".to_string())
        );
        assert_eq!(split_time("dentist"), (String::new(), "dentist".to_string()));
        assert_eq!(
            split_time("09:30 standup"),
            ("09:30".to_string(), "standup".to_string())
        );
        assert_eq!(split_time("call 7"), (String::new(), "call 7".to_string()));
    }
}