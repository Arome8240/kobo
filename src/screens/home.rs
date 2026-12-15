//! Home: greeting, balance card, quick actions and recent activity.

use nilk::prelude::*;

use super::tab_content;
use crate::Route;
use crate::data::{self, Direction, Tile, Transaction};
use crate::theme::*;
use crate::ui::*;

#[component]
pub fn Home() -> Widget {
    let nav = use_navigator::<Route>();
    let hidden = use_signal(|| false);
    tab_content(
        24.0,
        vec![
            header(),
            balance_card(hidden(), move || hidden.set(!hidden.peek())),
            quick_actions(move || nav.push(Route::Send)),
            recent(move || nav.push(Route::Activity)),
        ],
    )
}

fn header() -> Widget {
    ui! {
        Row(spacing: 12, children: [
            {initials(data::USER_INITIALS, 44.0, FULL, 14.0, ACCENT_TINT, ACCENT)},
            Expanded(child: Column(cross_axis_alignment: CrossAxisAlignment::Start, children: [
                Text("Good morning", style: meta()),
                Text(data::USER_NAME, style: display(18.0, 24.0, 600, 0.0)),
            ])),
            {round_button("bell", |_| {})},
        ])
    }
}

fn balance_card(hidden: bool, toggle: impl Fn() + 'static) -> Widget {
    let balance = if hidden {
        "₦••••••"
    } else {
        data::BALANCE
    };
    let content = ui! {
        Column(cross_axis_alignment: CrossAxisAlignment::Stretch, spacing: 8, children: [
            // Room for the eye button, which sits over the card's corner.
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
        ])
    };
    // The eye button: 44 px, 12 px in from the card's top right corner, as
    // the handoff's negative margins place it.
    let eye = tappable(
        ui! {
            Container(
                width: 44,
                height: 44,
                alignment: Alignment::CENTER,
                child: {icon(if hidden { "eye-off" } else { "eye" }, 18.0, white(0.72))},
            )
        },
        move |_| toggle(),
    );
    ui! {
        Container(
            decoration: rounded(INK, 24.0),
            child: Stack(children: [
                Padding(padding: EdgeInsets::all(24), child: {content}),
                Positioned(top: 12, right: 12, child: {eye}),
            ]),
        )
    }
}

fn quick_actions(on_send: impl Fn() + 'static) -> Widget {
    let action = |label: &str, icon_name: &str, primary: bool| {
        let tile = if primary {
            icon_tile(icon_name, 56.0, 22.0, 18.0, ACCENT, WHITE)
        } else {
            ui! {
                Container(
                    width: 56,
                    height: 56,
                    decoration: outlined(18.0),
                    alignment: Alignment::CENTER,
                    child: {icon(icon_name, 22.0, INK)},
                )
            }
        };
        ui! {
            Column(spacing: 8, children: [
                {tile},
                Text(label, style: body(13.0, 16.0, 500)),
            ])
        }
    };
    ui! {
        Row(spacing: 8, children: [
            Expanded(child: {tappable(action("Send", "arrow-up-right", true), move |_| on_send())}),
            Expanded(child: {action("Receive", "arrow-down-left", false)}),
            Expanded(child: {action("Bills", "receipt", false)}),
            Expanded(child: {action("Airtime", "phone", false)}),
        ])
    }
}

fn recent(on_see_all: impl Fn() + 'static) -> Widget {
    let see_all = tappable(
        ui! {
            Container(
                height: 44,
                alignment: Alignment::CENTER_RIGHT,
                child: Text("See all", style: body(14.0, 20.0, 600).color(ACCENT)),
            )
        },
        move |_| on_see_all(),
    );
    ui! {
        Container(
            decoration: card(),
            padding: EdgeInsets::symmetric(16, 8),
            child: Column(cross_axis_alignment: CrossAxisAlignment::Stretch, spacing: 4, children: [
                Row(main_axis_alignment: MainAxisAlignment::SpaceBetween, children: [
                    Text("Recent", style: display(17.0, 22.0, 600, 0.0)),
                    {see_all},
                ]),
                Column(cross_axis_alignment: CrossAxisAlignment::Stretch, children: [
                    for t in data::recent() { {recent_row(t)} }
                ]),
            ]),
        )
    }
}

fn recent_row(t: &Transaction) -> Widget {
    let tile = match t.home_tile {
        Tile::Icon(name) => icon_tile(name, 40.0, 18.0, 12.0, t.tile_bg, t.tile_fg),
        Tile::Initials(text) => initials(text, 40.0, 12.0, 12.0, t.tile_bg, t.tile_fg),
    };
    let amount_color = if t.direction == Direction::In {
        POSITIVE
    } else {
        INK
    };
    // Each row has the divider above it, the first one too.
    ui! {
        Column(cross_axis_alignment: CrossAxisAlignment::Stretch, children: [
            {divider()},
            Padding(padding: EdgeInsets::symmetric(0, 10), child: Row(spacing: 12, children: [
                {tile},
                Expanded(child: Column(cross_axis_alignment: CrossAxisAlignment::Start, spacing: 2, children: [
                    Text(t.name, style: title()),
                    Text(t.home_meta, style: meta()),
                ])),
                Text(t.amount, style: title().color(amount_color)),
            ])),
        ])
    }
}
