//! Liquid Glass seasonal themes (60-30-10) and whole-application opaqueness.
//!
//! GTK has no backdrop-filter, so Liquid Glass here is the honest GTK
//! equivalent: translucent tinted glass, a specular top highlight (inset
//! shadows), a 1px rim, soft layered shadows and large radii — applied
//! identically to the bar and every pop-up window through `css::sheet`.
//!
//! Seasonal palettes follow the three-colour rule from the 12-seasons
//! system: the base colour covers ~60% (glass tint), the secondary ~30%
//! (cards, wells, tiles) and the accent ~10% (buttons, highlights, today).

use smooth_core::config::Season;
use smooth_shapes::color::{Color, Palette};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeasonPalette {
    pub name: &'static str,
    pub base: u32,
    pub secondary: u32,
    pub accent: u32,
}

pub const SPRING: SeasonPalette = SeasonPalette {
    name: "Spring",
    base: 0xf5efe0,      // cream
    secondary: 0xf2c9d8, // blush pink
    accent: 0x6d9a6a,    // sage green
};
pub const SUMMER: SeasonPalette = SeasonPalette {
    name: "Summer",
    base: 0xf4f8ff,      // white
    secondary: 0x7fa8d9, // denim blue
    accent: 0xff6f61,    // coral
};
pub const AUTUMN: SeasonPalette = SeasonPalette {
    name: "Autumn",
    base: 0xc8a06a,      // camel
    secondary: 0x6b7043, // olive
    accent: 0xc05a2e,    // rust
};
pub const WINTER: SeasonPalette = SeasonPalette {
    name: "Winter",
    base: 0x2b2e33,      // charcoal
    secondary: 0xe8e2d4, // ivory
    accent: 0x8e2f3f,    // burgundy
};

pub fn season_palette(season: Season) -> Option<SeasonPalette> {
    match season {
        Season::Auto => None,
        Season::Spring => Some(SPRING),
        Season::Summer => Some(SUMMER),
        Season::Autumn => Some(AUTUMN),
        Season::Winter => Some(WINTER),
    }
}

/// Opaqueness factor relative to the default 85%: at 85 the sheet is
/// unchanged; 100 makes glass near-solid, 20 makes it very clear.
pub fn opacity_factor(opacity_pct: f32) -> f32 {
    (opacity_pct.clamp(20.0, 100.0) / 85.0).clamp(0.2, 1.25)
}

/// Scale a colour's alpha by the opaqueness factor (default 85% = unchanged).
pub fn scaled_alpha(c: Color, factor: f32) -> Color {
    c.alpha((c.a * factor).clamp(0.04, 1.0))
}

/// Build a palette from a seasonal 60-30-10 palette. Text polarity follows
/// the base (60%) colour: light bases get dark text, dark bases light text,
/// so all four seasons stay legible.
pub fn seasonal_palette(sp: SeasonPalette, strength: f32) -> Palette {
    let base = smooth_shapes::color::rgb(sp.base);
    let secondary = smooth_shapes::color::rgb(sp.secondary);
    let accent = smooth_shapes::color::rgb(sp.accent);
    let dark = base.luminance() < 0.28;
    let mut p = Palette::new(dark, accent, strength.clamp(0.3, 0.95));
    // 60% — the glass itself.
    let top = base.mix(Color::WHITE, 0.12);
    let bottom = base.mix(Color::BLACK, 0.10);
    p.tint = (
        top.alpha(strength.clamp(0.3, 0.95)),
        bottom.alpha((strength + 0.06).min(0.97)),
    );
    p.solid = bottom;
    // 30% — cards, wells, tiles, tracks.
    p.card = secondary.alpha(if dark { 0.55 } else { 0.38 });
    p.well = secondary.alpha(if dark { 0.45 } else { 0.30 });
    p.track = secondary.alpha(if dark { 0.55 } else { 0.42 });
    p.raised = secondary.alpha(if dark { 0.75 } else { 0.55 });
    p.glow = secondary.alpha(if dark { 0.35 } else { 0.28 });
    p.line = secondary.alpha(if dark { 0.5 } else { 0.45 });
    p.rim = (Color::WHITE.alpha(if dark { 0.22 } else { 0.65 }), secondary.alpha(0.35));
    // 10% — accent, kept from Palette::new (it darkens light accents for contrast).
    p.dark = dark;
    if dark {
        p.text = Color::WHITE;
        p.dim = Color::WHITE.alpha(0.72);
        p.faint = Color::WHITE.alpha(0.5);
    } else {
        p.text = rgb_text_on(base);
        p.dim = p.text.alpha(0.72);
        p.faint = p.text.alpha(0.52);
    }
    p
}

fn rgb_text_on(base: Color) -> Color {
    if base.contrast(Color::BLACK) >= base.contrast(Color::WHITE) {
        smooth_shapes::color::rgb(0x1c1a16)
    } else {
        Color::WHITE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_seasons_have_distinct_60_30_10_triples() {
        let all = [SPRING, SUMMER, AUTUMN, WINTER];
        for s in all {
            assert_ne!(s.base, s.secondary);
            assert_ne!(s.secondary, s.accent);
            assert_ne!(s.base, s.accent);
            assert!(s.name.len() > 3);
        }
        assert_eq!(SPRING.base, 0xf5efe0);
        assert_eq!(WINTER.accent, 0x8e2f3f);
    }

    #[test]
    fn opacity_default_is_neutral_and_clamped() {
        assert!((opacity_factor(85.0) - 1.0).abs() < 1e-6);
        assert!(opacity_factor(100.0) > opacity_factor(20.0));
        assert!(opacity_factor(1000.0) <= 1.25);
        assert!(opacity_factor(0.0) >= 0.2);
    }

    #[test]
    fn seasonal_palettes_keep_text_contrast() {
        for s in [SPRING, SUMMER, AUTUMN, WINTER] {
            let p = seasonal_palette(s, 0.62);
            let base = smooth_shapes::color::rgb(s.base);
            // Text must read on the glass tint (opaque-ish check via solid).
            assert!(
                p.text.contrast(p.solid) >= 4.5,
                "{} text {} on solid {}",
                s.name,
                p.text.hex(),
                p.solid.hex()
            );
            assert!(p.text.contrast(base) >= 3.0, "{} text on base", s.name);
            assert_ne!(p.accent, smooth_shapes::color::rgb(s.base));
        }
        assert!(!seasonal_palette(SUMMER, 0.62).dark);
        assert!(seasonal_palette(WINTER, 0.62).dark);
    }
}
