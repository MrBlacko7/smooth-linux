//! The look: Smooth's palette (from `smooth-shapes`, the very code the Windows build paints with) turned
//! into a GTK style sheet. Windows has DWM for real glass; GTK has translucent tinted panels, rounded
//! corners, rims and shadows — the closest same-look equivalent.

use smooth_core::config::{Border, Glass, Look};
use smooth_shapes::color::{Color, Palette};

fn rgba(c: Color) -> String {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!(
        "rgba({}, {}, {}, {:.3})",
        q(c.r),
        q(c.g),
        q(c.b),
        c.a.clamp(0.0, 1.0)
    )
}

/// `radius` in pixels for islands and panels; the pill is always a full capsule.
/// `look.opacity` (20–100, default 85) scales every glass surface's alpha,
/// for the bar and all pop-up windows alike.
pub fn sheet(p: &Palette, look: &Look, radius: f32, font_px: f32) -> String {
    let factor = crate::glass::opacity_factor(look.opacity);
    let sc = |c: Color| crate::glass::scaled_alpha(c, factor);
    let solid = matches!(look.glass, Glass::Solid);
    let (bg0, bg1) = if solid {
        (rgba(sc(p.solid)), rgba(sc(p.solid)))
    } else {
        (rgba(sc(p.tint.0)), rgba(sc(p.tint.1)))
    };
    let hover = if solid { rgba(sc(p.raised)) } else { rgba(sc(p.glow)) };
    let border = match look.border {
        Border::Off => "none".to_string(),
        Border::Clear => format!("1px solid {}", rgba(sc(p.rim.0).alpha(0.55))),
        Border::Normal => format!("1px solid {}", rgba(sc(p.rim.1).alpha(0.8))),
    };
    let shadow_a = (look.shadows.clamp(0.0, 100.0) / 100.0) * 0.45;
    // Liquid Glass specular: a bright top edge and soft bottom edge, inside
    // the glass, layered over the drop shadow.
    let specular = if radius > 4.0 {
        "box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.30), inset 0 -1px 0 rgba(0, 0, 0, 0.07), ".to_string()
    } else {
        String::new()
    };
    let shadow = if shadow_a > 0.01 {
        format!("{specular}0 4px 16px rgba(0, 0, 0, {shadow_a:.2}), 0 1px 4px rgba(0, 0, 0, {:.2});", shadow_a * 0.6)
    } else if !specular.is_empty() {
        format!("box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.30), inset 0 -1px 0 rgba(0, 0, 0, 0.07);")
    } else {
        String::new()
    };
    let edge = match p.edge {
        Some(e) => format!("outline: 1px solid {};", rgba(e)),
        None => String::new(),
    };
    let font = if look.font.trim().is_empty() {
        String::new()
    } else {
        format!("font-family: '{}', sans-serif;", look.font.trim())
    };

    format!(
        r#"
.drag-handle {{ background: transparent; min-height: 10px; }}
.drag-handle:hover {{ background: rgba(255, 255, 255, 0.06); }}
window {{ background: transparent; {font} }}
window.smooth-bar {{ background: transparent; }}
.island {{
  background: linear-gradient(180deg, {bg0}, {bg1});
  border-radius: {radius}px;
  border: {border};
  {shadow}
  {edge}
  color: {text};
  padding: 3px 10px;
  font-size: {fontpx}px;
}}
.island:hover {{ background: linear-gradient(180deg, {hover}, {bg1}); }}
.bar-sheet {{
  background: linear-gradient(180deg, {bg0}, {bg1});
  border-radius: {radius}px;
  border: {border};
  {shadow}
  {edge}
  padding: 4px 8px;
}}
.island-label {{ color: {text}; }}
.island-dim {{ color: {dim}; font-size: {smallpx}px; }}
.pill {{ border-radius: 999px; padding: 3px 16px; }}
.pill-dot {{ font-size: {fontpx}px; }}
.panel {{
  background: linear-gradient(180deg, {bg0}, {bg1});
  border-radius: {radius}px;
  border: {border};
  {shadow}
  color: {text};
}}
.panel-title {{ color: {dim}; font-size: {smallpx}px; font-weight: 600; }}
button.flat {{
  background: transparent; border: none; box-shadow: none; outline: none;
  color: {text}; border-radius: {radius}px; padding: 4px 8px;
}}
button.flat:hover {{ background: {hover}; }}
button.suggested {{ background: {accent}; color: {on_accent}; }}
entry {{
  background: {well}; color: {text}; border: 1px solid {line};
  border-radius: {radius}px; box-shadow: none; padding: 6px 10px; caret-color: {accent};
}}
entry:focus {{ border-color: {accent}; }}
scale trough {{ background: {track}; border-radius: 999px; min-height: 6px; border: none; }}
scale highlight {{ background: {accent}; border-radius: 999px; }}
scale slider {{ background: {text}; border-radius: 999px; min-width: 14px; min-height: 14px; border: none; margin: -5px; }}
levelbar {{ min-height: 5px; }}
levelbar block {{ border-radius: 999px; min-width: 5px; }}
levelbar block.filled {{ background: {accent}; }}
levelbar block.empty {{ background: {track}; }}
levelbar block.full {{ background: {accent}; }}
levelbar.low block.filled {{ background: {good}; }}
levelbar.high block.filled {{ background: {warn}; }}
levelbar.critical block.filled {{ background: {bad}; }}
.row {{ border-radius: {radius}px; padding: 6px 10px; color: {text}; }}
.row:hover {{ background: {hover}; }}
.row.sel {{ background: {accent}; color: {on_accent}; }}
.tile {{
  background: {well}; border-radius: {radius}px; border: {border};
  color: {text}; min-width: 96px; min-height: 72px; padding: 8px;
}}
.tile:hover {{ background: {hover}; }}
.tile.on {{ background: {accent}; color: {on_accent}; }}
.tile.off {{ opacity: 0.45; }}
.section {{ margin: 6px 0; }}
.meter-track {{ background: {track}; border-radius: 999px; min-height: 5px; }}
.meter-fill {{ background: {accent}; border-radius: 999px; min-height: 5px; }}
.toast {{ color: {text}; }}
.card {{
  background: {well}; border-radius: {radius}px; border: {border};
  color: {text}; padding: 10px;
}}
.chip {{
  background: {well}; color: {text}; border: {border};
  border-radius: 999px; padding: 2px 12px; font-size: {smallpx}px;
}}
.chip:hover {{ background: {hover}; }}
.art {{
  background: linear-gradient(135deg, {accent}, {bg1});
  border-radius: {radius}px; min-width: 56px; min-height: 56px;
  font-size: 22px; color: {on_accent};
}}
.clock {{ font-size: 30px; font-weight: 700; color: {text}; }}
.cal-day {{
  min-width: 30px; min-height: 30px; border-radius: 999px;
  color: {text}; font-size: {smallpx}px; background: transparent; border: none;
}}
.cal-day:hover {{ background: {hover}; }}
.cal-today {{ background: {accent}; color: {on_accent}; font-weight: 700; }}
.cal-selected {{ outline: 2px solid {accent}; outline-offset: -2px; }}
.qs-tile {{
  background: {well}; border-radius: {radius}px; border: {border};
  color: {text}; min-height: 52px; padding: 6px 10px;
}}
.qs-tile:hover {{ background: {hover}; }}
.qs-tile.on {{ background: {accent}; color: {on_accent}; }}
.qs-ico {{
  min-width: 34px; min-height: 34px; border-radius: 999px;
  background: {track}; font-size: 15px;
}}
.qs-grid {{
  background: {well}; border-radius: {radius}px; border: {border};
  color: {text}; min-width: 76px; min-height: 62px; padding: 6px 4px;
}}
.qs-grid:hover {{ background: {hover}; }}
.qs-grid.on {{ background: {accent}; color: {on_accent}; }}
.avatar {{
  min-width: 30px; min-height: 30px; border-radius: 999px;
  background: {accent}; color: {on_accent}; font-weight: 700;
}}
.event-time {{ color: {accent}; font-weight: 600; }}
.progress {{ min-height: 4px; }}
scrollbar {{ background: transparent; }}
scrollbar slider {{ background: {line}; border-radius: 999px; min-width: 5px; }}
"#,
        radius = radius.round(),
        fontpx = font_px.round(),
        smallpx = (font_px * 0.82).round(),
        text = rgba(p.text),
        dim = rgba(p.dim),
        well = rgba(sc(p.well)),
        track = rgba(sc(p.track)),
        line = rgba(sc(p.line)),
        accent = rgba(sc(p.accent)),
        on_accent = rgba(p.on_accent),
        good = rgba(p.good),
        warn = rgba(p.warn),
        bad = rgba(p.bad),
    )
}