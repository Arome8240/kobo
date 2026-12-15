//! Transfer sent: the success state, the receipt, Share receipt and Done.

use nilk::prelude::*;

use crate::data::RECIPIENT;
use crate::theme::*;
use crate::ui::*;
use crate::use_go_home;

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

#[component]
pub fn TransferSent(amount: String) -> Widget {
    let go_home = use_go_home();
    use_back_handler(move || {
        go_home();
        true
    });
    let share = {
        let text = receipt_text(&amount);
        move |_| {
            let text = text.clone();
            spawn(async move {
                if let Err(e) = nilk_share::text(&text, Some("Kobo receipt")).await {
                    nilk::log::warn!("couldn't share the receipt: {e}");
                }
            });
        }
    };
    page(
        ui! {
            Padding(padding: EdgeInsets::all(SCREEN_PADDING), child: Column(
                cross_axis_alignment: CrossAxisAlignment::Stretch,
                spacing: 24,
                children: [
                    {success(&amount)},
                    {receipt()},
                    Spacer(),
                    Column(cross_axis_alignment: CrossAxisAlignment::Stretch, spacing: 12, children: [
                        {secondary_button("Share receipt", "share", INK, share)},
                        {primary_button("Done", move |_| go_home())},
                    ]),
                ],
            ))
        },
        true,
    )
}

fn success(amount: &str) -> Widget {
    // The handoff's 12 px ring is a shadow outside the 88 px circle: here
    // a 112 px circle behind it, with 12 px less padding above and below.
    let badge = ui! {
        Container(
            width: 112,
            height: 112,
            decoration: rounded(POSITIVE.with_opacity(0.06), FULL),
            alignment: Alignment::CENTER,
            child: {icon_tile("check-bold", 88.0, 40.0, FULL, POSITIVE_TINT, POSITIVE)},
        )
    };
    ui! {
        Column(children: [
            SizedBox(height: 44),
            {badge},
            SizedBox(height: 12),
            Text(
                "₦{amount} sent",
                style: display(36.0, 42.0, 600, -0.03),
                text_align: TextAlign::Center,
            ),
            SizedBox(height: 12),
            Text(
                "to {RECIPIENT.name} · {RECIPIENT.account}",
                style: body(15.0, 22.0, 400).color(MUTED),
                text_align: TextAlign::Center,
            ),
        ])
    }
}

fn receipt() -> Widget {
    let row = |label: &str, value: Widget, first: bool| {
        ui! {
            Column(cross_axis_alignment: CrossAxisAlignment::Stretch, children: [
                if !first { {divider()} },
                Padding(padding: EdgeInsets::symmetric(0, 14), child: Row(
                    main_axis_alignment: MainAxisAlignment::SpaceBetween,
                    spacing: 12,
                    children: [
                        Text(label, style: body(14.0, 20.0, 400).color(MUTED)),
                        {value},
                    ],
                )),
            ])
        }
    };
    let status = ui! {
        Container(
            padding: EdgeInsets::symmetric(10, 2),
            decoration: rounded(POSITIVE_TINT, FULL),
            child: Text("Completed", style: body(13.0, 16.0, 600).color(POSITIVE)),
        )
    };
    let value = |text: &str| ui! { Text(text, style: body(14.0, 20.0, 500)) };
    let reference = ui! {
        Text(REFERENCE, style: body(13.0, 20.0, 500).font_family(mono_family()))
    };
    ui! {
        Container(
            decoration: card(),
            padding: EdgeInsets::symmetric(20, 8),
            child: Column(cross_axis_alignment: CrossAxisAlignment::Stretch, children: [
                {row("Status", status, true)},
                {row("Date", value(DATE), false)},
                {row("Fee", value(FEE), false)},
                {row("Reference", reference, false)},
            ]),
        )
    }
}
