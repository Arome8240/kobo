use nilk::prelude::*;

use crate::components::{Avatar, Card};
use crate::data::RECIPIENT;
use crate::theme::*;

/// Who the money goes to, with Change.
#[component]
pub fn RecipientCard() -> Widget {
    ui! {
        Card(padding: EdgeInsets::symmetric(16, 14), child: Row(spacing: 12, children: [
            Avatar(initials: RECIPIENT.initials, size: 44.0_f32, font_size: 14.0_f32, bg: ACCENT_TINT, fg: ACCENT),
            Expanded(child: Column(cross_axis_alignment: CrossAxisAlignment::Start, spacing: 2, children: [
                Text(RECIPIENT.name, style: title()),
                Text(RECIPIENT.account, style: meta()),
            ])),
            Container(
                height: 36,
                padding: EdgeInsets::symmetric(14, 0),
                decoration: rounded(NEUTRAL, FULL),
                alignment: Alignment::CENTER,
                child: Text("Change", style: body(13.0, 18.0, 600)),
            ),
        ]))
    }
}
