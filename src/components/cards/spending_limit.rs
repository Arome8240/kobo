use nilk::prelude::*;

use crate::components::Card;
use crate::theme::*;

/// Spent of the monthly limit, as the bar's share (31%).
const SPENT_SHARE: f32 = 0.31;

/// The monthly limit and how much of it is spent.
#[component]
pub fn SpendingLimit() -> Widget {
    ui! {
        Card(padding: EdgeInsets::symmetric(20, 16), child: Column(
            cross_axis_alignment: CrossAxisAlignment::Stretch,
            spacing: 10,
            children: [
                Row(main_axis_alignment: MainAxisAlignment::SpaceBetween, spacing: 12, children: [
                    Text("Monthly limit", style: body(14.0, 20.0, 600)),
                    Text("₦62,450 of ₦200,000", style: body(14.0, 20.0, 400).color(MUTED)),
                ]),
                ClipRRect(border_radius: BorderRadius::circular(FULL), child: Container(
                    height: 8,
                    color: DIVIDER,
                    child: Row(children: [
                        Expanded(flex: SPENT_SHARE, child: Container(height: 8, decoration: rounded(ACCENT, FULL))),
                        Expanded(flex: 1.0 - SPENT_SHARE, child: SizedBox()),
                    ]),
                )),
            ],
        ))
    }
}
