use nilk::prelude::*;

use crate::components::Icon;
use crate::data;
use crate::theme::*;

/// The dark balance card. The eye button hides and shows the balance.
#[component]
pub fn BalanceCard() -> Widget {
    let hidden = use_signal(|| false);
    let balance = if hidden() {
        "₦••••••"
    } else {
        data::BALANCE
    };
    // The eye button is 44 px, 12 px in from the card's top right corner,
    // as the handoff's negative margins place it, so it sits over the
    // content's first row.
    ui! {
        Container(
            decoration: rounded(INK, 24.0),
            child: Stack(children: [
                Padding(padding: EdgeInsets::all(24), child: Column(
                    cross_axis_alignment: CrossAxisAlignment::Stretch,
                    spacing: 8,
                    children: [
                        SizedBox(height: 20, child: Text(
                            "Available balance",
                            style: body(14.0, 20.0, 400).color(white(0.72)),
                        )),
                        Text(balance, style: display(40.0, 44.0, 600, -0.03).color(WHITE), max_lines: 1),
                        Padding(padding: EdgeInsets::only(0, 8, 0, 0), child: Row(
                            main_axis_alignment: MainAxisAlignment::SpaceBetween,
                            spacing: 12,
                            children: [
                                Text("Savings •••• 4821", style: body(13.0, 18.0, 400).color(white(0.72))),
                                Container(
                                    padding: EdgeInsets::symmetric(10, 4),
                                    decoration: rounded(white(0.12), FULL),
                                    child: Text("+₦32,400 this month", style: body(13.0, 18.0, 600).color(WHITE)),
                                ),
                            ],
                        )),
                    ],
                )),
                Positioned(top: 12, right: 12, child: GestureDetector(
                    on_tap: move |_| hidden.set(!hidden.peek()),
                    child: Container(
                        width: 44,
                        height: 44,
                        alignment: Alignment::CENTER,
                        child: Icon(
                            name: if hidden() { "eye-off" } else { "eye" },
                            size: 18.0_f32,
                            color: white(0.72),
                        ),
                    ),
                )),
            ]),
        )
    }
}
