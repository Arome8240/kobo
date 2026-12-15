//! Cards: the virtual debit card, the monthly limit, and the card's
//! switches.

use nilk::prelude::*;

use super::tab_content;
use crate::theme::*;
use crate::ui::*;
use crate::{CardControls, data, use_kobo};

/// Spent of the monthly limit, as the bar's share (31%).
const SPENT_SHARE: f32 = 0.31;

#[component]
pub fn Cards() -> Widget {
    let kobo = use_kobo();
    let controls = (kobo.card)();
    let toggle = move |change: fn(&mut CardControls)| {
        let mut c = kobo.card.peek();
        change(&mut c);
        kobo.card.set(c);
    };
    tab_content(
        20.0,
        vec![
            ui! {
                Row(main_axis_alignment: MainAxisAlignment::SpaceBetween, children: [
                    Text("Cards", style: display(28.0, 34.0, 600, -0.02)),
                    {round_button("plus", |_| {})},
                ])
            },
            bank_card(controls.frozen),
            limit(),
            switches(controls, toggle),
        ],
    )
}

fn bank_card(frozen: bool) -> Widget {
    let faint = white(0.75);
    let ring = |size: f32| {
        ui! {
            Container(
                width: size,
                height: size,
                decoration: BoxDecoration::new()
                    .shape(BoxShape::Circle)
                    .border(Border::all(white(0.14), 1.5)),
            )
        }
    };
    let content = ui! {
        Column(
            cross_axis_alignment: CrossAxisAlignment::Stretch,
            main_axis_alignment: MainAxisAlignment::SpaceBetween,
            children: [
                Row(main_axis_alignment: MainAxisAlignment::SpaceBetween, children: [
                    Text("kobo", style: display(20.0, 24.0, 700, -0.02).color(WHITE)),
                    Container(
                        padding: EdgeInsets::symmetric(10, 4),
                        decoration: rounded(white(0.18), FULL),
                        child: Text(
                            if frozen { "Frozen" } else { "Virtual debit" },
                            style: body(12.0, 16.0, 600).color(WHITE),
                        ),
                    ),
                ]),
                Text("•••• •••• •••• 4821", style: display(20.0, 24.0, 500, 0.12).color(WHITE)),
                Row(
                    main_axis_alignment: MainAxisAlignment::SpaceBetween,
                    cross_axis_alignment: CrossAxisAlignment::End,
                    children: [
                        Column(cross_axis_alignment: CrossAxisAlignment::Start, spacing: 2, children: [
                            Text("Card holder", style: body(13.0, 18.0, 400).color(faint)),
                            Text(data::USER_NAME, style: body(13.0, 18.0, 600).color(WHITE)),
                        ]),
                        Column(cross_axis_alignment: CrossAxisAlignment::End, spacing: 2, children: [
                            Text("Expires", style: body(13.0, 18.0, 400).color(faint)),
                            Text("12/29", style: body(13.0, 18.0, 600).color(WHITE)),
                        ]),
                    ],
                ),
            ],
        )
    };
    // The two rings: a 260 px square 90 px past the right edge and 70 px
    // above the top, clipped by the card.
    ui! {
        ClipRRect(border_radius: BorderRadius::circular(CARD_RADIUS), child: Container(
            height: 214,
            color: if frozen { FROZEN } else { ACCENT },
            child: Stack(fit: StackFit::Expand, children: [
                Positioned(right: -90, top: -70, width: 260, height: 260, child: Stack(
                    alignment: Alignment::CENTER,
                    children: [{ring(257.5)}, {ring(181.5)}],
                )),
                Padding(padding: EdgeInsets::all(22), child: {content}),
            ]),
        ))
    }
}

fn limit() -> Widget {
    ui! {
        Container(
            decoration: card(),
            padding: EdgeInsets::symmetric(20, 16),
            child: Column(cross_axis_alignment: CrossAxisAlignment::Stretch, spacing: 10, children: [
                Row(main_axis_alignment: MainAxisAlignment::SpaceBetween, spacing: 12, children: [
                    Text("Monthly limit", style: body(14.0, 20.0, 600)),
                    Text("₦62,450 of ₦200,000", style: body(14.0, 20.0, 400).color(MUTED)),
                ]),
                ClipRRect(border_radius: BorderRadius::circular(FULL), child: Container(
                    height: 8,
                    color: DIVIDER,
                    child: Row(children: [
                        Expanded(flex: SPENT_SHARE, child: Container(
                            height: 8,
                            decoration: rounded(ACCENT, FULL),
                        )),
                        Expanded(flex: 1.0 - SPENT_SHARE, child: SizedBox()),
                    ]),
                )),
            ]),
        )
    }
}

fn switches(c: CardControls, toggle: impl Fn(fn(&mut CardControls)) + Copy + 'static) -> Widget {
    let row = move |label: &str,
                    hint: &str,
                    on: bool,
                    on_color: Color,
                    first: bool,
                    change: fn(&mut CardControls)| {
        let content = ui! {
            Container(
                height: 56,
                alignment: Alignment::CENTER_LEFT,
                child: Row(main_axis_alignment: MainAxisAlignment::SpaceBetween, spacing: 12, children: [
                    Column(cross_axis_alignment: CrossAxisAlignment::Start, spacing: 2, children: [
                        Text(label, style: title()),
                        Text(hint, style: meta()),
                    ]),
                    {switch(on, on_color)},
                ]),
            )
        };
        // The whole row toggles, so the target is the row's 56 px height.
        ui! {
            Column(cross_axis_alignment: CrossAxisAlignment::Stretch, children: [
                Container(height: 1, color: if first { Colors::TRANSPARENT } else { DIVIDER }),
                {tappable(content, move |_| toggle(change))},
            ])
        }
    };
    let freeze_hint = if c.frozen {
        "All payments are paused"
    } else {
        "Pause it if it goes missing"
    };
    ui! {
        Container(
            decoration: card(),
            padding: EdgeInsets::symmetric(20, 4),
            child: Column(cross_axis_alignment: CrossAxisAlignment::Stretch, children: [
                {row("Freeze card", freeze_hint, c.frozen, INK, true, |c| c.frozen = !c.frozen)},
                {row("Online payments", "Shops and subscriptions", c.online, ACCENT, false, |c| c.online = !c.online)},
                {row("Tap to pay", "In-store contactless", c.contactless, ACCENT, false, |c| c.contactless = !c.contactless)},
            ]),
        )
    }
}
