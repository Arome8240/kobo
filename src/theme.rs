//! Kobo's design tokens: the colors, type and shapes from the handoff.

use nilk::prelude::*;

// Colors
pub const BACKGROUND: Color = Color::new(0xFFF6_F6F3);
pub const SURFACE: Color = Color::new(0xFFFF_FFFF);
pub const INK: Color = Color::new(0xFF11_1111);
pub const MUTED: Color = Color::new(0xFF5E_5E5A);
pub const BORDER: Color = Color::new(0xFFE3_E3DE);
pub const DIVIDER: Color = Color::new(0xFFEE_EEEA);
pub const NEUTRAL: Color = Color::new(0xFFF0_F0EC);
pub const SWITCH_OFF: Color = Color::new(0xFFD6_D6D0);
pub const ACCENT: Color = Color::new(0xFF2F_4BE0);
pub const ACCENT_TINT: Color = Color::new(0xFFE4_E7FB);
pub const POSITIVE: Color = Color::new(0xFF1E_7A3C);
pub const POSITIVE_TINT: Color = Color::new(0xFFE6_F4EA);
pub const WARM: Color = Color::new(0xFFA4_500F);
pub const WARM_TINT: Color = Color::new(0xFFFB_EFE3);
pub const DANGER: Color = Color::new(0xFFB4_2318);
pub const FROZEN: Color = Color::new(0xFF4A_4A46);
pub const WHITE: Color = Color::new(0xFFFF_FFFF);

/// White at `alpha` (0-1), for text and fills on the dark cards.
pub fn white(alpha: f32) -> Color {
    WHITE.with_opacity(alpha)
}

// Type
pub const DISPLAY: &str = "Space Grotesk";
pub const BODY: &str = "Inter";

/// The receipt reference's monospace font: each platform's own.
pub fn mono_family() -> &'static str {
    if cfg!(target_os = "ios") {
        "Menlo"
    } else {
        "monospace"
    }
}

/// Space Grotesk: headings and big numbers. `line` is the line height in
/// pixels, `tracking` the letter spacing in em.
pub fn display(size: f32, line: f32, weight: u16, tracking: f32) -> TextStyle {
    TextStyle::new()
        .font_family(DISPLAY)
        .font_size(size)
        .height(line / size)
        .font_weight(FontWeight(weight))
        .letter_spacing(tracking * size)
        .color(INK)
}

/// Inter: everything else.
pub fn body(size: f32, line: f32, weight: u16) -> TextStyle {
    TextStyle::new()
        .font_family(BODY)
        .font_size(size)
        .height(line / size)
        .font_weight(FontWeight(weight))
        .color(INK)
}

/// 15 px semibold: list titles and amounts.
pub fn title() -> TextStyle {
    body(15.0, 20.0, 600)
}

/// 13 px muted: meta lines under titles.
pub fn meta() -> TextStyle {
    body(13.0, 18.0, 400).color(MUTED)
}

// Shape and spacing
pub const SCREEN_PADDING: f32 = 24.0;
pub const CARD_RADIUS: f32 = 20.0;
pub const FULL: f32 = 9999.0;

pub fn rounded(color: Color, radius: f32) -> BoxDecoration {
    BoxDecoration::new()
        .color(color)
        .border_radius(BorderRadius::circular(radius))
}

/// A white card with the 20 px radius.
pub fn card() -> BoxDecoration {
    rounded(SURFACE, CARD_RADIUS)
}

/// A white pill or circle with the 1 px border.
pub fn outlined(radius: f32) -> BoxDecoration {
    rounded(SURFACE, radius).border(Border::all(BORDER, 1))
}
