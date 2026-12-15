use nilk::prelude::*;

use super::Icon;
use crate::theme::*;

/// The 44 px round white button with a border and an icon.
#[component]
pub fn RoundButton(icon: String, on_tap: EventHandler<TapEvent>) -> Widget {
    ui! {
        GestureDetector(
            on_tap: move |e| on_tap.call(e),
            child: Container(
                width: 44,
                height: 44,
                decoration: outlined(FULL),
                alignment: Alignment::CENTER,
                child: Icon(name: icon, size: 20.0_f32, color: INK),
            ),
        )
    }
}
