use nilk::prelude::*;

use crate::theme::*;

/// A screen's light background, padded out of the status bar and, with
/// `bottom_inset`, the gesture bar.
#[component]
pub fn Screen(child: Widget, #[props(default)] bottom_inset: bool) -> Widget {
    let safe = use_safe_area();
    let bottom = if bottom_inset { safe.bottom } else { 0.0 };
    ui! {
        Container(
            color: BACKGROUND,
            padding: EdgeInsets::only(0, safe.top, 0, bottom),
            child: {child.clone()},
        )
    }
}
