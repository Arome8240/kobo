use nilk::prelude::*;

use crate::theme::*;

/// A white card with the 20 px radius, or another `color` and `radius`.
#[component]
pub fn Card(
    padding: EdgeInsets,
    child: Widget,
    #[props(default = SURFACE)] color: Color,
    #[props(default = CARD_RADIUS)] radius: f32,
) -> Widget {
    ui! {
        Container(
            padding: padding,
            decoration: rounded(color, radius),
            child: {child.clone()},
        )
    }
}
