use nilk::prelude::*;

use crate::components::IconTile;
use crate::data::RECIPIENT;
use crate::theme::*;

/// The check in its ring, "₦… sent", and who it went to.
#[component]
pub fn SuccessBanner(amount: String) -> Widget {
    // The handoff's 12 px ring is a shadow outside the 88 px circle: here
    // a 112 px circle behind it, with 12 px less padding above and below.
    ui! {
        Column(children: [
            SizedBox(height: 44),
            Container(
                width: 112,
                height: 112,
                decoration: rounded(POSITIVE.with_opacity(0.06), FULL),
                alignment: Alignment::CENTER,
                child: IconTile(icon: "check-bold", size: 88.0_f32, icon_size: 40.0_f32, radius: FULL, bg: POSITIVE_TINT, fg: POSITIVE),
            ),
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
