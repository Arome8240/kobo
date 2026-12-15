use nilk::prelude::*;

use crate::components::{Card, Divider, Icon};
use crate::theme::*;

/// The settings. Statements opens Activity.
#[component]
pub fn SettingsList() -> Widget {
    ui! {
        Card(padding: EdgeInsets::symmetric(8, 4), child: Column(
            cross_axis_alignment: CrossAxisAlignment::Stretch,
            children: [
                SettingsRow(label: "Personal details", icon: "user", first: true),
                SettingsRow(label: "Security and PIN", icon: "lock"),
                SettingsRow(label: "Notifications", icon: "bell"),
                Link(href: "/activity", child: SettingsRow(label: "Statements", icon: "file-text")),
                SettingsRow(label: "Help and support", icon: "help"),
            ],
        ))
    }
}

/// A 52 px row: icon, label, chevron; a divider above all but the first.
#[component]
fn SettingsRow(label: String, icon: String, #[props(default)] first: bool) -> Widget {
    ui! {
        Column(cross_axis_alignment: CrossAxisAlignment::Stretch, children: [
            if !first { Divider() },
            Container(
                height: 52,
                padding: EdgeInsets::symmetric(12, 0),
                child: Row(spacing: 14, children: [
                    Icon(name: icon, size: 20.0_f32, color: INK),
                    Expanded(child: Text(label, style: body(15.0, 20.0, 500))),
                    Icon(name: "chevron-right", size: 18.0_f32, color: MUTED),
                ]),
            ),
        ])
    }
}
