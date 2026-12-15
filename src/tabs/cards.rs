use nilk::prelude::*;

use crate::components::cards::{BankCard, CardControls, SpendingLimit};
use crate::components::{RoundButton, TabContent};
use crate::theme::*;
use crate::use_kobo;

/// The card, its monthly limit and its switches.
#[component]
pub fn CardsTab() -> Widget {
    let frozen = (use_kobo().card)().frozen;
    ui! {
        TabContent(gap: 20.0_f32, children: [
            Row(main_axis_alignment: MainAxisAlignment::SpaceBetween, children: [
                Text("Cards", style: display(28.0, 34.0, 600, -0.02)),
                RoundButton(icon: "plus", on_tap: |_| {}),
            ]),
            BankCard(frozen: frozen),
            SpendingLimit(),
            CardControls(),
        ])
    }
}
