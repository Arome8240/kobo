use nilk::prelude::*;

use crate::theme::*;

/// The 56 px accent button: white 17 px semibold text.
#[component]
pub fn PrimaryButton(label: String, on_tap: EventHandler<TapEvent>) -> Widget {
    ui! {
        GestureDetector(
            on_tap: move |e| on_tap.call(e),
            child: Container(
                height: 56,
                decoration: rounded(ACCENT, FULL),
                alignment: Alignment::CENTER,
                child: Text(label, style: body(17.0, 22.0, 600).color(WHITE), max_lines: 1),
            ),
        )
    }
}
