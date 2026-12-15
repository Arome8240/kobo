//! Profile: avatar, verified badge, account number with Copy, the
//! settings list and Log out.

use std::time::Duration;

use nilk::prelude::*;

use super::tab_content;
use crate::theme::*;
use crate::ui::*;
use crate::{Route, data};

/// How long Copy reads "Copied".
const COPIED_FOR: Duration = Duration::from_secs(2);

#[component]
pub fn Profile() -> Widget {
    let nav = use_navigator::<Route>();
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
    tab_content(
        20.0,
        vec![
            ui! { Text("Profile", style: display(28.0, 34.0, 600, -0.02)) },
            identity(),
            account(copied(), copy),
            settings(move || nav.push(Route::Activity)),
            // Logging out isn't part of the handoff.
            secondary_button("Log out", "logout", DANGER, |_| {}),
        ],
    )
}

fn identity() -> Widget {
    let badge = ui! {
        Container(
            padding: EdgeInsets::symmetric(10, 2),
            decoration: rounded(POSITIVE_TINT, FULL),
            child: Row(main_axis_size: MainAxisSize::Min, spacing: 6, children: [
                {icon("check-heavy", 12.0, POSITIVE)},
                Text("Verified · Tier 2", style: body(12.0, 18.0, 600).color(POSITIVE)),
            ]),
        )
    };
    ui! {
        Row(spacing: 16, children: [
            {initials(data::USER_INITIALS, 64.0, FULL, 20.0, ACCENT_TINT, ACCENT)},
            Column(cross_axis_alignment: CrossAxisAlignment::Start, spacing: 6, children: [
                Text(data::USER_NAME, style: display(20.0, 26.0, 600, 0.0)),
                {badge},
            ]),
        ])
    }
}

fn account(copied: bool, copy: impl FnMut(TapEvent) + 'static) -> Widget {
    let button = ui! {
        Container(
            height: 40,
            padding: EdgeInsets::symmetric(14, 0),
            decoration: rounded(white(0.14), FULL),
            alignment: Alignment::CENTER,
            child: Row(main_axis_size: MainAxisSize::Min, spacing: 6, children: [
                {icon(if copied { "check-heavy" } else { "copy" }, 16.0, WHITE)},
                Text(if copied { "Copied" } else { "Copy" }, style: body(13.0, 18.0, 600).color(WHITE)),
            ]),
        )
    };
    ui! {
        Container(
            decoration: rounded(INK, CARD_RADIUS),
            padding: EdgeInsets::symmetric(20, 16),
            child: Row(spacing: 12, children: [
                Expanded(child: Column(cross_axis_alignment: CrossAxisAlignment::Start, spacing: 2, children: [
                    Text("Your account number", style: body(13.0, 18.0, 400).color(white(0.72))),
                    Text(data::ACCOUNT_NUMBER, style: display(22.0, 28.0, 600, 0.04).color(WHITE)),
                ])),
                {tappable(button, copy)},
            ]),
        )
    }
}

fn settings(on_statements: impl Fn() + 'static) -> Widget {
    let row = |label: &str, icon_name: &str, first: bool| {
        ui! {
            Column(cross_axis_alignment: CrossAxisAlignment::Stretch, children: [
                if !first { {divider()} },
                Container(
                    height: 52,
                    padding: EdgeInsets::symmetric(12, 0),
                    child: Row(spacing: 14, children: [
                        {icon(icon_name, 20.0, INK)},
                        Expanded(child: Text(label, style: body(15.0, 20.0, 500))),
                        {icon("chevron-right", 18.0, MUTED)},
                    ]),
                ),
            ])
        }
    };
    ui! {
        Container(
            decoration: card(),
            padding: EdgeInsets::symmetric(8, 4),
            child: Column(cross_axis_alignment: CrossAxisAlignment::Stretch, children: [
                {row("Personal details", "user", true)},
                {row("Security and PIN", "lock", false)},
                {row("Notifications", "bell", false)},
                {tappable(row("Statements", "file-text", false), move |_| on_statements())},
                {row("Help and support", "help", false)},
            ]),
        )
    }
}
