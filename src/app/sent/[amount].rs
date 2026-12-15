//! `/sent/:amount`: Transfer sent, for an amount as shown (`15,000`).

use nilk::prelude::*;

use crate::components::sent::{Receipt, SuccessBanner, receipt_text};
use crate::components::{PrimaryButton, Screen, SecondaryButton};
use crate::theme::*;
use crate::use_go_home;

#[component]
pub fn Page(amount: String) -> Widget {
    let go_home = use_go_home();
    use_back_handler(move || {
        go_home();
        true
    });
    let text = receipt_text(&amount);
    let share = move |_| {
        let text = text.clone();
        spawn(async move {
            if let Err(e) = nilk_share::text(&text, Some("Kobo receipt")).await {
                nilk::log::warn!("couldn't share the receipt: {e}");
            }
        });
    };
    ui! {
        Screen(bottom_inset: true, child: Padding(
            padding: EdgeInsets::all(SCREEN_PADDING),
            child: Column(cross_axis_alignment: CrossAxisAlignment::Stretch, spacing: 24, children: [
                SuccessBanner(amount: amount.clone()),
                Receipt(),
                Spacer(),
                Column(cross_axis_alignment: CrossAxisAlignment::Stretch, spacing: 12, children: [
                    SecondaryButton(label: "Share receipt", icon: "share", color: INK, on_tap: share),
                    PrimaryButton(label: "Done", on_tap: move |_| go_home()),
                ]),
            ]),
        ))
    }
}
