use nilk::prelude::*;

use super::{Divider, Icon};
use crate::theme::*;
use crate::{Tab, use_kobo};

/// The bottom tab bar of Home, Cards and Profile. Payments opens Send
/// money.
#[component]
pub fn TabBar(current: Tab) -> Widget {
    let safe = use_safe_area();
    // Four equal items: where the handoff's space-around puts its four
    // 64 px ones.
    ui! {
        Column(cross_axis_alignment: CrossAxisAlignment::Stretch, children: [
            Divider(color: BORDER),
            Container(
                color: SURFACE,
                padding: EdgeInsets::only(8, 8, 8, 16.0 + safe.bottom),
                child: Row(children: [
                    Expanded(child: TabItem(label: "Home", icon: "home", tab: Tab::Home, current: current)),
                    Expanded(child: TabItem(label: "Cards", icon: "card", tab: Tab::Cards, current: current)),
                    Expanded(child: Link(href: "/send", child: TabLabel(label: "Payments", icon: "arrow-up-right", selected: false))),
                    Expanded(child: TabItem(label: "Profile", icon: "user", tab: Tab::Profile, current: current)),
                ]),
            ),
        ])
    }
}

/// A tab's item: selects it.
#[component]
fn TabItem(label: String, icon: String, tab: Tab, current: Tab) -> Widget {
    let kobo = use_kobo();
    ui! {
        GestureDetector(
            on_tap: move |_| kobo.tab.set(tab),
            child: TabLabel(label: label, icon: icon, selected: tab == current),
        )
    }
}

/// An item's icon over its label: accent and bold when selected.
#[component]
fn TabLabel(label: String, icon: String, selected: bool) -> Widget {
    let color = if selected { ACCENT } else { MUTED };
    let weight = if selected { 700 } else { 500 };
    ui! {
        Container(
            height: 48,
            padding: EdgeInsets::only(0, 4, 0, 0),
            child: Column(spacing: 4, children: [
                Icon(name: icon, size: 22.0_f32, color: color),
                Text(label, style: body(12.0, 16.0, weight).color(color)),
            ]),
        )
    }
}
