use nilk::prelude::*;

use crate::components::{Avatar, Icon};
use crate::data;
use crate::theme::*;

/// The avatar, the name and the Verified badge.
#[component]
pub fn ProfileHeader() -> Widget {
    ui! {
        Row(spacing: 16, children: [
            Avatar(initials: data::USER_INITIALS, size: 64.0_f32, font_size: 20.0_f32, bg: ACCENT_TINT, fg: ACCENT),
            Column(cross_axis_alignment: CrossAxisAlignment::Start, spacing: 6, children: [
                Text(data::USER_NAME, style: display(20.0, 26.0, 600, 0.0)),
                Container(
                    padding: EdgeInsets::symmetric(10, 2),
                    decoration: rounded(POSITIVE_TINT, FULL),
                    child: Row(main_axis_size: MainAxisSize::Min, spacing: 6, children: [
                        Icon(name: "check-heavy", size: 12.0_f32, color: POSITIVE),
                        Text("Verified · Tier 2", style: body(12.0, 18.0, 600).color(POSITIVE)),
                    ]),
                ),
            ]),
        ])
    }
}
