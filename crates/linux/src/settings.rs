//! The settings window: the same options the Windows build keeps under Settings — general,
//! look, bar, islands and home panel — written to the same `config.toml`.

use gtk::prelude::*;
use smooth_core::config::{Config, Edge, Glass, Hide, Island, Season, Theme};

use crate::config_path;

const LANGS: &[&str] = &[
    "auto", "en", "id", "ca", "cs", "da", "de", "et", "es", "fr", "hr", "it", "lv", "lt", "hu",
    "nl", "nb", "pl", "pt", "ro", "sk", "sl", "sr", "fi", "sv", "vi", "tr", "el", "bg", "kk",
    "ru", "uk", "ar", "fa", "hi", "bn", "th", "ja", "zh-Hans", "zh-Hant", "ko",
];

fn combo(items: &[&str], current: usize) -> gtk::ComboBoxText {
    let c = gtk::ComboBoxText::new();
    for it in items {
        c.append_text(it);
    }
    c.set_active(Some(current as u32));
    c
}

fn row(text: &str, widget: &impl IsA<gtk::Widget>) -> gtk::Box {
    let b = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let l = gtk::Label::new(Some(text));
    l.set_halign(gtk::Align::Start);
    l.set_hexpand(true);
    b.append(&l);
    b.append(widget);
    b
}

pub fn show(sheet: String) {
    let cfg = Config::load(&config_path());

    let win = gtk::Window::builder()
        .title("Smooth settings")
        .build();
    win.set_decorated(false);
    let handle = crate::drag::grab_handle();
    crate::drag::make_draggable(&win, &handle);
    win.set_default_size(560, 680);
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
    let root = gtk::Box::new(gtk::Orientation::Vertical, 8);
    root.set_margin_top(14);
    root.set_margin_bottom(14);
    root.set_margin_start(14);
    root.set_margin_end(14);
    scroll.set_child(Some(&root));
    win.set_child(Some(&scroll));

    fn title(root: &gtk::Box, text: &str) {
        let l = gtk::Label::new(Some(text));
        l.add_css_class("panel-title");
        l.set_halign(gtk::Align::Start);
        l.set_margin_top(8);
        root.append(&l);
    }

    // General
    title(&root, "General");
    let lang_items: Vec<&str> = LANGS.to_vec();
    let d_lang = combo(
        &lang_items,
        lang_items
            .iter()
            .position(|l| *l == cfg.general.language)
            .unwrap_or(0),
    );
    root.append(&row("Language", &d_lang));
    let e_name = gtk::Entry::new();
    e_name.set_text(&cfg.general.name);
    e_name.set_hexpand(true);
    root.append(&row("Your name", &e_name));
    let s_size = gtk::Scale::with_range(gtk::Orientation::Horizontal, 50.0, 200.0, 5.0);
    s_size.set_value(((cfg.general.size * 100.0).clamp(50.0, 200.0)) as f64);
    s_size.set_hexpand(true);
    root.append(&row("UI size", &s_size));
    let sw_taskbar = gtk::Switch::new();
    sw_taskbar.set_active(cfg.general.replace_taskbar);
    root.append(&row("Replace the taskbar", &sw_taskbar));
    let sw_win = gtk::Switch::new();
    sw_win.set_active(cfg.general.win_key);
    root.append(&row("Win key opens Start", &sw_win));
    let sw_clips = gtk::Switch::new();
    sw_clips.set_active(cfg.general.clips_key);
    root.append(&row("Win+V opens the clipboard", &sw_clips));
    let sw_alt = gtk::Switch::new();
    sw_alt.set_active(cfg.general.alt_tab);
    root.append(&row("Alt+Tab opens our switcher", &sw_alt));

    // Look
    title(&root, "Look");
    let d_theme = combo(
        &["Auto", "Dark", "Light"],
        match cfg.look.theme {
            Theme::Auto => 0,
            Theme::Dark => 1,
            Theme::Light => 2,
        },
    );
    root.append(&row("Theme", &d_theme));
    // Seasonal 60-30-10 colour theme: base 60%, secondary 30%, accent 10%.
    let d_season = combo(
        &[
            "Auto (wallpaper)",
            "Spring — Cream / Blush Pink / Sage",
            "Summer — White / Denim Blue / Coral",
            "Autumn — Camel / Olive / Rust",
            "Winter — Charcoal / Ivory / Burgundy",
        ],
        match cfg.look.season {
            Season::Auto => 0,
            Season::Spring => 1,
            Season::Summer => 2,
            Season::Autumn => 3,
            Season::Winter => 4,
        },
    );
    root.append(&row("Colour theme (60-30-10)", &d_season));
    let s_opacity = gtk::Scale::with_range(gtk::Orientation::Horizontal, 20.0, 100.0, 1.0);
    s_opacity.set_digits(0);
    s_opacity.set_value(cfg.look.opacity.clamp(20.0, 100.0) as f64);
    s_opacity.set_hexpand(true);
    root.append(&row("Opaqueness % (whole app)", &s_opacity));
    let d_glass = combo(
        &["Live", "Wallpaper", "Solid"],
        match cfg.look.glass {
            Glass::Live => 0,
            Glass::Wallpaper => 1,
            Glass::Solid => 2,
        },
    );
    root.append(&row("Glass", &d_glass));
    let s_tint = gtk::Scale::with_range(gtk::Orientation::Horizontal, 30.0, 95.0, 1.0);
    s_tint.set_value(((cfg.look.tint * 100.0).clamp(30.0, 95.0)) as f64);
    s_tint.set_hexpand(true);
    root.append(&row("Glass tint (more solid →)", &s_tint));
    let s_shadows = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 100.0, 1.0);
    s_shadows.set_value(cfg.look.shadows.clamp(0.0, 100.0) as f64);
    s_shadows.set_hexpand(true);
    root.append(&row("Shadows", &s_shadows));
    let s_corners = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 100.0, 1.0);
    s_corners.set_value(cfg.look.corners.clamp(0.0, 100.0) as f64);
    s_corners.set_hexpand(true);
    root.append(&row("Corners", &s_corners));
    let d_border = combo(
        &["Normal", "Clear", "Off"],
        match cfg.look.border {
            smooth_core::config::Border::Normal => 0,
            smooth_core::config::Border::Clear => 1,
            smooth_core::config::Border::Off => 2,
        },
    );
    root.append(&row("Border", &d_border));
    let e_accent = gtk::Entry::new();
    e_accent.set_text(&cfg.look.accent);
    e_accent.set_hexpand(true);
    e_accent.set_placeholder_text(Some("#rrggbb, empty follows the wallpaper"));
    root.append(&row("Accent", &e_accent));
    let e_font = gtk::Entry::new();
    e_font.set_text(&cfg.look.font);
    e_font.set_hexpand(true);
    root.append(&row("Font", &e_font));

    // Bar
    title(&root, "Bar");
    let d_edge = combo(
        &["Bottom", "Top", "Left", "Right"],
        match cfg.bar.edge {
            Edge::Bottom => 0,
            Edge::Top => 1,
            Edge::Left => 2,
            Edge::Right => 3,
        },
    );
    root.append(&row("Edge", &d_edge));
    let d_hide = combo(
        &["Never", "Covered", "Always"],
        match cfg.bar.hide {
            Hide::Never => 0,
            Hide::Covered => 1,
            Hide::Always => 2,
        },
    );
    root.append(&row("Hide", &d_hide));
    let sw_locked = gtk::Switch::new();
    sw_locked.set_active(cfg.bar.locked);
    root.append(&row("Locked (no dragging)", &sw_locked));
    let sw_all = gtk::Switch::new();
    sw_all.set_active(cfg.bar.all_screens);
    root.append(&row("Every screen", &sw_all));
    let sw_float = gtk::Switch::new();
    sw_float.set_active(cfg.bar.floating_panels);
    root.append(&row("Floating panels", &sw_float));
    let sw_line = gtk::Switch::new();
    sw_line.set_active(cfg.bar.line);
    root.append(&row("Line under the bar", &sw_line));
    let sw_alert = gtk::Switch::new();
    sw_alert.set_active(cfg.bar.on_alert);
    root.append(&row("Come out on an alert", &sw_alert));

    // Islands
    title(&root, "Islands");
    let mut island_checks: Vec<(Island, gtk::CheckButton)> = Vec::new();
    for island in Island::ALL {
        let chk = gtk::CheckButton::new();
        chk.set_active(cfg.bar.order.contains(island));
        chk.set_label(Some(match island {
            Island::Status => "Status (date, weather, load)",
            Island::Pill => "Pill",
            Island::Apps => "Apps",
            Island::Memory => "Memory",
            Island::Cpu => "Processor",
            Island::Gpu => "Graphics card",
            Island::Disk => "Disks",
            Island::Network => "Network",
            Island::Ai => "AI plan limits",
            Island::Github => "GitHub activity",
            Island::ScreenTime => "Screen time",
            Island::Wallpaper => "Wallpaper",
            Island::Tray => "Tray",
            Island::Desktops => "Virtual desktops",
            Island::ShowDesktop => "Show desktop",
        }));
        root.append(&chk);
        island_checks.push((island.clone(), chk));
    }

    // Quick settings: the tiles Win+A shows, and the switches over them.
    title(&root, "Quick settings");
    let mut tile_checks: Vec<(smooth_core::config::Tile, gtk::CheckButton)> = Vec::new();
    let tile_grid = gtk::Grid::new();
    tile_grid.set_column_spacing(12);
    tile_grid.set_row_spacing(2);
    for (i, t) in smooth_core::config::Tile::ALL.iter().enumerate() {
        let chk = gtk::CheckButton::new();
        chk.set_active(cfg.quick.tiles.contains(t));
        chk.set_label(Some(match t {
            smooth_core::config::Tile::Network => "Wi-Fi",
            smooth_core::config::Tile::Bluetooth => "Bluetooth",
            smooth_core::config::Tile::Sound => "Sound",
            smooth_core::config::Tile::Power => "Power",
            smooth_core::config::Tile::Vpn => "VPN",
            smooth_core::config::Tile::Quiet => "Quiet",
            smooth_core::config::Tile::Focus => "Focus",
            smooth_core::config::Tile::Theme => "Theme",
            smooth_core::config::Tile::Screenshot => "Screenshot",
            smooth_core::config::Tile::ColourPicker => "Colour picker",
            smooth_core::config::Tile::NightLight => "Night light",
            smooth_core::config::Tile::DarkMode => "Dark",
            smooth_core::config::Tile::Airplane => "Airplane",
            smooth_core::config::Tile::Hotspot => "Hotspot",
            smooth_core::config::Tile::BatterySaver => "Battery saver",
            smooth_core::config::Tile::Microphones => "Mute mics",
            smooth_core::config::Tile::Cast => "Cast",
            smooth_core::config::Tile::Project => "Second screen",
            smooth_core::config::Tile::Accessibility => "Accessibility",
        }));
        tile_grid.attach(&chk, (i % 2) as i32, (i / 2) as i32, 1, 1);
        tile_checks.push((t.clone(), chk));
    }
    root.append(&tile_grid);
    let sw_pct = gtk::Switch::new();
    sw_pct.set_active(cfg.quick.percent);
    root.append(&row("Write percents on the sliders", &sw_pct));
    let sw_chime = gtk::Switch::new();
    sw_chime.set_active(cfg.quick.chime);
    root.append(&row("Chime", &sw_chime));
    let sw_drives = gtk::Switch::new();
    sw_drives.set_active(cfg.quick.drives);
    root.append(&row("Drives", &sw_drives));
    let sw_q_all = gtk::Switch::new();
    sw_q_all.set_active(cfg.quick.all_screens);
    root.append(&row("Every screen", &sw_q_all));

    // Clock and status
    title(&root, "Clock and status");
    let sw_secs = gtk::Switch::new();
    sw_secs.set_active(cfg.status.seconds);
    root.append(&row("Seconds in the clock", &sw_secs));
    let sw_two = gtk::Switch::new();
    sw_two.set_active(cfg.status.two_lines);
    root.append(&row("Two lines", &sw_two));
    let sw_devs = gtk::Switch::new();
    sw_devs.set_active(cfg.status.devices);
    root.append(&row("Keyboard and battery on the bar", &sw_devs));
    let d_batt = combo(
        &["Always", "Low", "Never"],
        match cfg.status.battery_percent {
            smooth_core::config::Percentage::Always => 0,
            smooth_core::config::Percentage::Low => 1,
            smooth_core::config::Percentage::Never => 2,
        },
    );
    root.append(&row("Battery percent", &d_batt));

    // Pill
    title(&root, "Pill");
    let sw_p_music = gtk::Switch::new();
    sw_p_music.set_active(cfg.pill.music);
    root.append(&row("Music", &sw_p_music));
    let sw_p_prog = gtk::Switch::new();
    sw_p_prog.set_active(cfg.pill.progress);
    root.append(&row("Progress", &sw_p_prog));
    let sw_p_lyr = gtk::Switch::new();
    sw_p_lyr.set_active(cfg.pill.lyrics);
    root.append(&row("Lyrics", &sw_p_lyr));
    let sw_p_chg = gtk::Switch::new();
    sw_p_chg.set_active(cfg.pill.changes);
    root.append(&row("Changes", &sw_p_chg));
    let sw_p_bright = gtk::Switch::new();
    sw_p_bright.set_active(cfg.pill.brightness);
    root.append(&row("Brightness", &sw_p_bright));
    let sw_p_keys = gtk::Switch::new();
    sw_p_keys.set_active(cfg.pill.keys);
    root.append(&row("Keys", &sw_p_keys));
    let d_rest = combo(
        &["Greeting", "Date", "Weather", "Words", "Dot", "Nothing"],
        match cfg.pill.at_rest {
            smooth_core::config::AtRest::Greeting => 0,
            smooth_core::config::AtRest::Date => 1,
            smooth_core::config::AtRest::Weather => 2,
            smooth_core::config::AtRest::Words => 3,
            smooth_core::config::AtRest::Dot => 4,
            smooth_core::config::AtRest::Nothing => 5,
        },
    );
    root.append(&row("When nothing is playing", &d_rest));

    // Start and search
    title(&root, "Start and search");
    let engine_names: Vec<&str> = smooth_core::config::Engine::KNOWN
        .iter()
        .map(|(_, n, _)| *n)
        .collect();
    let d_engine = combo(
        &engine_names,
        smooth_core::config::Engine::KNOWN
            .iter()
            .position(|(e, _, _)| *e == cfg.search.engine)
            .unwrap_or(0),
    );
    root.append(&row("Search engine", &d_engine));
    let d_start_at = combo(
        &["Pill", "Middle", "Button"],
        match cfg.search.start_at {
            smooth_core::config::StartAt::Pill => 0,
            smooth_core::config::StartAt::Middle => 1,
            smooth_core::config::StartAt::Button => 2,
        },
    );
    root.append(&row("Start opens at", &d_start_at));
    let d_apps_as = combo(
        &["Grid", "List"],
        match cfg.search.apps_as {
            smooth_core::config::AppsAs::Grid => 0,
            smooth_core::config::AppsAs::List => 1,
        },
    );
    root.append(&row("Apps shown as", &d_apps_as));
    let sw_pinned = gtk::Switch::new();
    sw_pinned.set_active(cfg.search.pinned);
    root.append(&row("Pinned", &sw_pinned));
    let sw_recent = gtk::Switch::new();
    sw_recent.set_active(cfg.search.recent);
    root.append(&row("Recent", &sw_recent));
    let sw_allapps = gtk::Switch::new();
    sw_allapps.set_active(cfg.search.all_apps);
    root.append(&row("All apps", &sw_allapps));
    let sw_places = gtk::Switch::new();
    sw_places.set_active(cfg.search.places);
    root.append(&row("Places", &sw_places));
    let sw_folders = gtk::Switch::new();
    sw_folders.set_active(cfg.search.folders);
    root.append(&row("Folders", &sw_folders));

    // Notifications
    title(&root, "Notifications");
    let sw_nd = gtk::Switch::new();
    sw_nd.set_active(cfg.alerts.do_not_disturb);
    root.append(&row("Do not disturb", &sw_nd));
    let sw_inpill = gtk::Switch::new();
    sw_inpill.set_active(cfg.alerts.in_pill);
    root.append(&row("In the pill", &sw_inpill));
    let sw_shots = gtk::Switch::new();
    sw_shots.set_active(cfg.alerts.shots);
    root.append(&row("Screenshots", &sw_shots));
    let sw_down = gtk::Switch::new();
    sw_down.set_active(cfg.alerts.downloads);
    root.append(&row("Downloads", &sw_down));
    let sw_flash = gtk::Switch::new();
    sw_flash.set_active(cfg.alerts.flashing);
    root.append(&row("Flashing", &sw_flash));
    let s_notif = gtk::Scale::with_range(gtk::Orientation::Horizontal, 1.0, 10.0, 1.0);
    s_notif.set_value(cfg.alerts.seconds.clamp(1, 10) as f64);
    s_notif.set_hexpand(true);
    root.append(&row("Show for (seconds)", &s_notif));

    // Clipboard
    title(&root, "Clipboard");
    let sw_clip = gtk::Switch::new();
    sw_clip.set_active(cfg.feeds.clipboard);
    root.append(&row("Keep the clipboard", &sw_clip));
    let sw_secrets = gtk::Switch::new();
    sw_secrets.set_active(cfg.feeds.skip_secrets);
    root.append(&row("Skip secrets", &sw_secrets));
    let s_forget = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 90.0, 1.0);
    s_forget.set_value(cfg.feeds.forget_days as f64);
    s_forget.set_hexpand(true);
    root.append(&row("Forget after (days)", &s_forget));
    let s_remember = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 30.0, 1.0);
    s_remember.set_value(cfg.feeds.remember as f64);
    s_remember.set_hexpand(true);
    root.append(&row("Remember the last (entries)", &s_remember));

    // Home extras
    title(&root, "Home extras");
    let s_focus = gtk::Scale::with_range(gtk::Orientation::Horizontal, 5.0, 90.0, 5.0);
    s_focus.set_value(cfg.home.focus_minutes as f64);
    s_focus.set_hexpand(true);
    root.append(&row("Focus minutes", &s_focus));
    let s_break = gtk::Scale::with_range(gtk::Orientation::Horizontal, 1.0, 30.0, 1.0);
    s_break.set_value(cfg.home.break_minutes as f64);
    s_break.set_hexpand(true);
    root.append(&row("Break minutes", &s_break));
    let s_remind = gtk::Scale::with_range(gtk::Orientation::Horizontal, 1.0, 60.0, 1.0);
    s_remind.set_value(cfg.home.remind_minutes as f64);
    s_remind.set_hexpand(true);
    root.append(&row("Remind every (minutes)", &s_remind));
    let mut timer_scales: Vec<gtk::Scale> = Vec::new();
    for (i, on) in cfg.home.timers.iter().enumerate() {
        let s = gtk::Scale::with_range(gtk::Orientation::Horizontal, 1.0, 180.0, 1.0);
        s.set_digits(0);
        s.set_value((*on).clamp(1, 180) as f64);
        s.set_hexpand(true);
        root.append(&row(if i == 0 { "First timer (minutes)" } else { "Second timer (minutes)" }, &s));
        timer_scales.push(s);
    }
    let sw_ring = gtk::Switch::new();
    sw_ring.set_active(cfg.home.ring);
    root.append(&row("Ring at the end", &sw_ring));

    // Tools and switcher
    title(&root, "Tools and switcher");
    let e_task = gtk::Entry::new();
    e_task.set_text(&cfg.tools.task_manager);
    e_task.set_hexpand(true);
    root.append(&row("Task manager", &e_task));
    let e_file = gtk::Entry::new();
    e_file.set_text(&cfg.tools.file_manager);
    e_file.set_hexpand(true);
    root.append(&row("File manager", &e_file));
    let e_set = gtk::Entry::new();
    e_set.set_text(&cfg.tools.settings);
    e_set.set_hexpand(true);
    root.append(&row("Settings app", &e_set));
    let sw_by_click = gtk::Switch::new();
    sw_by_click.set_active(cfg.switcher.by_click);
    root.append(&row("Open by click", &sw_by_click));
    let sw_this = gtk::Switch::new();
    sw_this.set_active(cfg.switcher.this_screen);
    root.append(&row("This screen only", &sw_this));
    let sw_same = gtk::Switch::new();
    sw_same.set_active(cfg.switcher.same_app);
    root.append(&row("Same app cycles", &sw_same));

    // Home panel
    title(&root, "Home panel");
    let sw_media = gtk::Switch::new();
    sw_media.set_active(cfg.home.media);
    root.append(&row("Music", &sw_media));
    let sw_timer = gtk::Switch::new();
    sw_timer.set_active(cfg.home.timer);
    root.append(&row("Timer", &sw_timer));
    let sw_stash = gtk::Switch::new();
    sw_stash.set_active(cfg.home.stash);
    root.append(&row("Stash", &sw_stash));
    let sw_todo = gtk::Switch::new();
    sw_todo.set_active(cfg.home.todo);
    root.append(&row("To-do", &sw_todo));
    let sw_notif = gtk::Switch::new();
    sw_notif.set_active(cfg.home.notifications);
    root.append(&row("Notifications", &sw_notif));
    let sw_cal = gtk::Switch::new();
    sw_cal.set_active(cfg.home.calendar);
    root.append(&row("Calendar", &sw_cal));

    // Save
    let save = gtk::Button::with_label("Save");
    save.add_css_class("suggested");
    let note = gtk::Label::new(Some(""));
    note.add_css_class("island-dim");
    note.set_halign(gtk::Align::Start);
    root.append(&save);
    root.append(&note);
    save.connect_clicked(move |_| {
        let mut c = cfg.clone();
        c.general.language = LANGS[d_lang.active().unwrap_or(0) as usize].to_string();
        c.general.name = e_name.text().to_string();
        c.general.size = s_size.value() as f32 / 100.0;
        c.general.replace_taskbar = sw_taskbar.is_active();
        c.general.win_key = sw_win.is_active();
        c.general.clips_key = sw_clips.is_active();
        c.general.alt_tab = sw_alt.is_active();
        c.look.theme = match d_theme.active().unwrap_or(0) {
            0 => Theme::Auto,
            1 => Theme::Dark,
            _ => Theme::Light,
        };
        c.look.glass = match d_glass.active().unwrap_or(0) {
            0 => Glass::Live,
            1 => Glass::Wallpaper,
            _ => Glass::Solid,
        };
        c.look.tint = s_tint.value() as f32 / 100.0;
        c.look.shadows = s_shadows.value() as f32;
        c.look.corners = s_corners.value() as f32;
        c.look.border = match d_border.active().unwrap_or(0) {
            0 => smooth_core::config::Border::Normal,
            1 => smooth_core::config::Border::Clear,
            _ => smooth_core::config::Border::Off,
        };
        c.look.accent = e_accent.text().to_string();
        c.look.font = e_font.text().to_string();
        c.look.season = match d_season.active().unwrap_or(0) {
            1 => Season::Spring,
            2 => Season::Summer,
            3 => Season::Autumn,
            4 => Season::Winter,
            _ => Season::Auto,
        };
        c.look.opacity = s_opacity.value() as f32;
        c.bar.edge = match d_edge.active().unwrap_or(0) {
            0 => Edge::Bottom,
            1 => Edge::Top,
            2 => Edge::Left,
            _ => Edge::Right,
        };
        c.bar.hide = match d_hide.active().unwrap_or(0) {
            0 => Hide::Never,
            1 => Hide::Covered,
            _ => Hide::Always,
        };
        c.bar.locked = sw_locked.is_active();
        c.bar.all_screens = sw_all.is_active();
        c.bar.floating_panels = sw_float.is_active();
        c.bar.line = sw_line.is_active();
        c.bar.on_alert = sw_alert.is_active();
        for (isl, chk) in &island_checks {
            if chk.is_active() {
                if !c.bar.order.contains(isl) {
                    c.bar.order.push(isl.clone());
                }
            } else {
                c.bar.order.retain(|i| i != isl);
            }
        }
        c.home.media = sw_media.is_active();
        c.home.timer = sw_timer.is_active();
        c.home.stash = sw_stash.is_active();
        c.home.todo = sw_todo.is_active();
        c.home.notifications = sw_notif.is_active();
        c.home.calendar = sw_cal.is_active();
        c.quick.tiles.clear();
        for (t, chk) in &tile_checks {
            if chk.is_active() {
                c.quick.tiles.push(t.clone());
            }
        }
        c.quick.percent = sw_pct.is_active();
        c.quick.chime = sw_chime.is_active();
        c.quick.drives = sw_drives.is_active();
        c.quick.all_screens = sw_q_all.is_active();
        c.status.seconds = sw_secs.is_active();
        c.status.two_lines = sw_two.is_active();
        c.status.devices = sw_devs.is_active();
        c.status.battery_percent = match d_batt.active().unwrap_or(0) {
            0 => smooth_core::config::Percentage::Always,
            1 => smooth_core::config::Percentage::Low,
            _ => smooth_core::config::Percentage::Never,
        };
        c.pill.music = sw_p_music.is_active();
        c.pill.progress = sw_p_prog.is_active();
        c.pill.lyrics = sw_p_lyr.is_active();
        c.pill.changes = sw_p_chg.is_active();
        c.pill.brightness = sw_p_bright.is_active();
        c.pill.keys = sw_p_keys.is_active();
        c.pill.at_rest = match d_rest.active().unwrap_or(0) {
            0 => smooth_core::config::AtRest::Greeting,
            1 => smooth_core::config::AtRest::Date,
            2 => smooth_core::config::AtRest::Weather,
            3 => smooth_core::config::AtRest::Words,
            4 => smooth_core::config::AtRest::Dot,
            _ => smooth_core::config::AtRest::Nothing,
        };
        c.search.engine = smooth_core::config::Engine::KNOWN
            .get(d_engine.active().unwrap_or(0) as usize)
            .map(|(e, _, _)| *e)
            .unwrap_or_default();
        c.search.start_at = match d_start_at.active().unwrap_or(0) {
            0 => smooth_core::config::StartAt::Pill,
            1 => smooth_core::config::StartAt::Middle,
            _ => smooth_core::config::StartAt::Button,
        };
        c.search.apps_as = match d_apps_as.active().unwrap_or(0) {
            0 => smooth_core::config::AppsAs::Grid,
            _ => smooth_core::config::AppsAs::List,
        };
        c.search.pinned = sw_pinned.is_active();
        c.search.recent = sw_recent.is_active();
        c.search.all_apps = sw_allapps.is_active();
        c.search.places = sw_places.is_active();
        c.search.folders = sw_folders.is_active();
        c.alerts.do_not_disturb = sw_nd.is_active();
        c.alerts.in_pill = sw_inpill.is_active();
        c.alerts.shots = sw_shots.is_active();
        c.alerts.downloads = sw_down.is_active();
        c.alerts.flashing = sw_flash.is_active();
        c.alerts.seconds = s_notif.value() as u32;
        c.feeds.clipboard = sw_clip.is_active();
        c.feeds.skip_secrets = sw_secrets.is_active();
        c.feeds.forget_days = s_forget.value() as u32;
        c.feeds.remember = s_remember.value() as usize;
        c.home.focus_minutes = s_focus.value() as i64;
        c.home.break_minutes = s_break.value() as i64;
        c.home.remind_minutes = s_remind.value() as i64;
        c.home.timers = [
            timer_scales.first().map_or(5, |s| s.value() as i64),
            timer_scales.get(1).map_or(15, |s| s.value() as i64),
        ];
        c.home.ring = sw_ring.is_active();
        c.tools.task_manager = e_task.text().to_string();
        c.tools.file_manager = e_file.text().to_string();
        c.tools.settings = e_set.text().to_string();
        c.switcher.by_click = sw_by_click.is_active();
        c.switcher.this_screen = sw_this.is_active();
        c.switcher.same_app = sw_same.is_active();
        match c.save(&config_path()) {
            Ok(()) => note.set_text("Saved — restart the bar to see it."),
            Err(e) => note.set_text(&format!("Could not save: {e}")),
        }
    });

    win.present();
    let loop_ = gtk::glib::MainLoop::new(None, false);
    let l2 = loop_.clone();
    win.connect_destroy(move |_| l2.quit());
    loop_.run();
}