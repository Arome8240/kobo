use std::time::Duration;

use nilk::prelude::*;

use crate::components::{Card, Icon};
use crate::data;
use crate::theme::*;

/// How long Copy reads "Copied".
const COPIED_FOR: Duration = Duration::from_secs(2);

/// The account number on the dark card, with Copy (to the clipboard).
#[component]
pub fn AccountNumber() -> Widget {
    let copied = use_signal(|| false);
    let copy = move |_| {
        spawn(async {
            if let Err(e) = nilk_clipboard::set_text(data::ACCOUNT_DIGITS).await {
                nilk::log::warn!("couldn't copy the account number: {e}");
            }
        });
        copied.set(true);
        spawn_then(nilk::task::sleep(COPIED_FOR), move |()| copied.set(false));
    };
    ui! {
        Card(color: INK, padding: EdgeInsets::symmetric(20, 16), child: Row(spacing: 12, children: [
            Expanded(child: Column(cross_axis_alignment: CrossAxisAlignment::Start, spacing: 2, children: [
                Text("Your account number", style: body(13.0, 18.0, 400).color(white(0.72))),
                Text(data::ACCOUNT_NUMBER, style: display(22.0, 28.0, 600, 0.04).color(WHITE)),
            ])),
            GestureDetector(on_tap: copy, child: Container(
                height: 40,
                padding: EdgeInsets::symmetric(14, 0),
                decoration: rounded(white(0.14), FULL),
                alignment: Alignment::CENTER,
                child: Row(main_axis_size: MainAxisSize::Min, spacing: 6, children: [
                    Icon(name: if copied() { "check-heavy" } else { "copy" }, size: 16.0_f32, color: WHITE),
                    Text(if copied() { "Copied" } else { "Copy" }, style: body(13.0, 18.0, 600).color(WHITE)),
                ]),
            )),
        ]))
    }
}
