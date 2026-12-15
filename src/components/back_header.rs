use nilk::prelude::*;

use super::RoundButton;
use crate::theme::*;

/// A pushed screen's title row, with the round back button.
#[component]
pub fn BackHeader(title: String, on_back: EventHandler<TapEvent>) -> Widget {
    ui! {
        Row(spacing: 12, children: [
            RoundButton(icon: "back", on_tap: move |e| on_back.call(e)),
            Text(title, style: display(20.0, 26.0, 600, 0.0)),
        ])
    }
}
