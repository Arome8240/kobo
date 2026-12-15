use nilk::prelude::*;

use crate::components::{Card, Divider};
use crate::data::RECIPIENT;
use crate::theme::*;

const DATE: &str = "15 Dec 2026, 09:51";
const FEE: &str = "₦0.00";
const REFERENCE: &str = "KB-151226-3381";

/// The text Share receipt sends.
pub fn receipt_text(amount: &str) -> String {
    format!(
        "Kobo transfer receipt\n\
         ₦{amount} sent to {} ({})\n\
         Status: Completed\nDate: {DATE}\nFee: {FEE}\nReference: {REFERENCE}",
        RECIPIENT.name, RECIPIENT.account
    )
}

/// Status, date, fee and reference.
#[component]
pub fn Receipt() -> Widget {
    ui! {
        Card(padding: EdgeInsets::symmetric(20, 8), child: Column(
            cross_axis_alignment: CrossAxisAlignment::Stretch,
            children: [
                ReceiptRow(label: "Status", first: true, child: Container(
                    padding: EdgeInsets::symmetric(10, 2),
                    decoration: rounded(POSITIVE_TINT, FULL),
                    child: Text("Completed", style: body(13.0, 16.0, 600).color(POSITIVE)),
                )),
                ReceiptRow(label: "Date", child: Text(DATE, style: body(14.0, 20.0, 500))),
                ReceiptRow(label: "Fee", child: Text(FEE, style: body(14.0, 20.0, 500))),
                ReceiptRow(label: "Reference", child: Text(
                    REFERENCE,
                    style: body(13.0, 20.0, 500).font_family(mono_family()),
                )),
            ],
        ))
    }
}

/// A label and its value, with a divider above all but the first.
#[component]
fn ReceiptRow(label: String, child: Widget, #[props(default)] first: bool) -> Widget {
    ui! {
        Column(cross_axis_alignment: CrossAxisAlignment::Stretch, children: [
            if !first { Divider() },
            Padding(padding: EdgeInsets::symmetric(0, 14), child: Row(
                main_axis_alignment: MainAxisAlignment::SpaceBetween,
                spacing: 12,
                children: [
                    Text(label, style: body(14.0, 20.0, 400).color(MUTED)),
                    {child.clone()},
                ],
            )),
        ])
    }
}
