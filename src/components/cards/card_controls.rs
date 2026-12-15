use nilk::prelude::*;

use crate::components::{Card, Divider, Switch};
use crate::theme::*;
use crate::{CardSettings, use_kobo};

/// Freeze card, Online payments and Tap to pay. Each row toggles its
/// switch; the settings live in the app's state, so they outlast a tab
/// switch.
#[component]
pub fn CardControls() -> Widget {
    let kobo = use_kobo();
    let s = (kobo.card)();
    let toggle = move |change: fn(&mut CardSettings)| {
        move |_| {
            let mut s = kobo.card.peek();
            change(&mut s);
            kobo.card.set(s);
        }
    };
    let freeze_hint = if s.frozen {
        "All payments are paused"
    } else {
        "Pause it if it goes missing"
    };
    ui! {
        Card(padding: EdgeInsets::symmetric(20, 4), child: Column(
            cross_axis_alignment: CrossAxisAlignment::Stretch,
            children: [
                SwitchRow(
                    label: "Freeze card",
                    hint: freeze_hint,
                    on: s.frozen,
                    on_color: INK,
                    first: true,
                    on_toggle: toggle(|s| s.frozen = !s.frozen),
                ),
                SwitchRow(
                    label: "Online payments",
                    hint: "Shops and subscriptions",
                    on: s.online,
                    on_color: ACCENT,
                    on_toggle: toggle(|s| s.online = !s.online),
                ),
                SwitchRow(
                    label: "Tap to pay",
                    hint: "In-store contactless",
                    on: s.contactless,
                    on_color: ACCENT,
                    on_toggle: toggle(|s| s.contactless = !s.contactless),
                ),
            ],
        ))
    }
}

/// A 56 px row: label and hint, and the switch. The whole row is the tap
/// target.
#[component]
fn SwitchRow(
    label: String,
    hint: String,
    on: bool,
    on_color: Color,
    on_toggle: EventHandler<TapEvent>,
    #[props(default)] first: bool,
) -> Widget {
    ui! {
        Column(cross_axis_alignment: CrossAxisAlignment::Stretch, children: [
            Divider(color: if first { Colors::TRANSPARENT } else { DIVIDER }),
            GestureDetector(
                on_tap: move |e| on_toggle.call(e),
                child: Container(
                    height: 56,
                    alignment: Alignment::CENTER_LEFT,
                    child: Row(main_axis_alignment: MainAxisAlignment::SpaceBetween, spacing: 12, children: [
                        Column(cross_axis_alignment: CrossAxisAlignment::Start, spacing: 2, children: [
                            Text(label, style: title()),
                            Text(hint, style: meta()),
                        ]),
                        Switch(on: on, on_color: on_color),
                    ]),
                ),
            ),
        ])
    }
}
