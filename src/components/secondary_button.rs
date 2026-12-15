use nilk::prelude::*;

use super::Icon;
use crate::theme::*;

/// The 52 px white button with a border, an icon and a label in `color`.
#[component]
pub fn SecondaryButton(
    label: String,
    icon: String,
    color: Color,
    on_tap: EventHandler<TapEvent>,
) -> Widget {
    ui! {
        GestureDetector(
            on_tap: move |e| on_tap.call(e),
            child: Container(
                height: 52,
                decoration: outlined(FULL),
                alignment: Alignment::CENTER,
                child: Row(main_axis_size: MainAxisSize::Min, spacing: 8, children: [
                    Icon(name: icon, size: 18.0_f32, color: color),
                    Text(label, style: body(16.0, 20.0, 600).color(color)),
                ]),
            ),
        )
    }
}
