use nilk::prelude::*;

use crate::theme::*;

/// The 52 × 32 switch: an `on_color` track with the knob at the right when
/// on. Its row handles the tap.
#[component]
pub fn Switch(on: bool, on_color: Color) -> Widget {
    ui! {
        Container(
            width: 52,
            height: 32,
            padding: EdgeInsets::all(3),
            decoration: rounded(if on { on_color } else { SWITCH_OFF }, FULL),
            alignment: if on { Alignment::CENTER_RIGHT } else { Alignment::CENTER_LEFT },
            child: Container(
                width: 26,
                height: 26,
                decoration: rounded(WHITE, FULL).box_shadow([BoxShadow::new()
                    .color(Color::new(0x3300_0000))
                    .offset(Offset::new(0, 1))
                    .blur_radius(3)]),
            ),
        )
    }
}
