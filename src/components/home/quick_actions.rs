use nilk::prelude::*;

use crate::components::{Icon, IconTile};
use crate::theme::*;

/// Send, Receive, Bills and Airtime. Send opens Send money.
#[component]
pub fn QuickActions() -> Widget {
    ui! {
        Row(spacing: 8, children: [
            Expanded(child: Link(href: "/send", child: QuickAction(label: "Send", icon: "arrow-up-right", primary: true))),
            Expanded(child: QuickAction(label: "Receive", icon: "arrow-down-left")),
            Expanded(child: QuickAction(label: "Bills", icon: "receipt")),
            Expanded(child: QuickAction(label: "Airtime", icon: "phone")),
        ])
    }
}

/// A 56 px tile over its label: accent for the primary action, white with
/// a border for the others.
#[component]
fn QuickAction(label: String, icon: String, #[props(default)] primary: bool) -> Widget {
    let tile = if primary {
        ui! { IconTile(icon: icon, size: 56.0_f32, icon_size: 22.0_f32, radius: 18.0_f32, bg: ACCENT, fg: WHITE) }
    } else {
        ui! {
            Container(
                width: 56,
                height: 56,
                decoration: outlined(18.0),
                alignment: Alignment::CENTER,
                child: Icon(name: icon, size: 22.0_f32, color: INK),
            )
        }
    };
    ui! {
        Column(spacing: 8, children: [
            {tile},
            Text(label, style: body(13.0, 16.0, 500)),
        ])
    }
}
