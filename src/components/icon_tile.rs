use nilk::prelude::*;

use super::Icon;
use crate::theme::*;

/// A rounded square (or circle) with an icon in it.
#[component]
pub fn IconTile(
    icon: String,
    size: f32,
    icon_size: f32,
    radius: f32,
    bg: Color,
    fg: Color,
) -> Widget {
    ui! {
        Container(
            width: size,
            height: size,
            decoration: rounded(bg, radius),
            alignment: Alignment::CENTER,
            child: Icon(name: icon, size: icon_size, color: fg),
        )
    }
}
