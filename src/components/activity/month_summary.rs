use nilk::prelude::*;

use crate::components::Card;
use crate::theme::*;

/// December's money in and out, and the bar of their shares.
#[component]
pub fn MonthSummary() -> Widget {
    ui! {
        Card(padding: EdgeInsets::all(20), child: Column(
            cross_axis_alignment: CrossAxisAlignment::Stretch,
            spacing: 16,
            children: [
                Text("December so far", style: body(13.0, 18.0, 600).color(MUTED)),
                Row(spacing: 16, children: [
                    Expanded(child: Figure(label: "Money in", amount: "₦450,000", color: POSITIVE)),
                    Expanded(child: Figure(label: "Money out", amount: "₦39,450", color: INK)),
                ]),
                Row(spacing: 4, children: [
                    Expanded(flex: 92, child: Container(height: 8, decoration: rounded(POSITIVE, FULL))),
                    Expanded(flex: 8, child: Container(height: 8, decoration: rounded(INK, FULL))),
                ]),
            ],
        ))
    }
}

#[component]
fn Figure(label: String, amount: String, color: Color) -> Widget {
    ui! {
        Column(cross_axis_alignment: CrossAxisAlignment::Start, spacing: 4, children: [
            Text(label, style: meta()),
            Text(amount, style: display(22.0, 28.0, 600, 0.0).color(color)),
        ])
    }
}
