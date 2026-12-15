use nilk::prelude::*;

use crate::theme::*;

/// Initials in a circle, or in a rounded square with `radius`.
#[component]
pub fn Avatar(
    initials: String,
    size: f32,
    font_size: f32,
    bg: Color,
    fg: Color,
    #[props(default = FULL)] radius: f32,
) -> Widget {
    ui! {
        Container(
            width: size,
            height: size,
            decoration: rounded(bg, radius),
            alignment: Alignment::CENTER,
            child: Text(initials, style: body(font_size, font_size * 1.25, 700).color(fg)),
        )
    }
}
