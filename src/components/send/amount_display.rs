use nilk::prelude::*;

use crate::data;
use crate::theme::*;

/// The amount (already formatted, like `15,000`), with the balance under it.
#[component]
pub fn AmountDisplay(amount: String) -> Widget {
    ui! {
        Padding(padding: EdgeInsets::symmetric(0, 8), child: Column(spacing: 6, children: [
            Text("Amount", style: meta()),
            Text(
                "₦{amount}",
                style: display(44.0, 52.0, 600, -0.03),
                max_lines: 1,
                soft_wrap: false,
            ),
            Text("Balance {data::BALANCE}", style: meta()),
        ]))
    }
}
