use nilk::prelude::*;

use crate::components::{Avatar, RoundButton};
use crate::data;
use crate::theme::*;

/// The avatar, "Good morning" and the name, and the notifications button.
#[component]
pub fn Greeting() -> Widget {
    ui! {
        Row(spacing: 12, children: [
            Avatar(initials: data::USER_INITIALS, size: 44.0_f32, font_size: 14.0_f32, bg: ACCENT_TINT, fg: ACCENT),
            Expanded(child: Column(cross_axis_alignment: CrossAxisAlignment::Start, children: [
                Text("Good morning", style: meta()),
                Text(data::USER_NAME, style: display(18.0, 24.0, 600, 0.0)),
            ])),
            RoundButton(icon: "bell", on_tap: |_| {}),
        ])
    }
}
