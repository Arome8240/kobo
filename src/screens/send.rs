//! Send money: recipient, the amount on a number pad, a note, and Send.

use nilk::prelude::*;

use crate::data::{self, RECIPIENT};
use crate::money::{self, Key};
use crate::theme::*;
use crate::ui::*;
use crate::{Route, use_go_home};

/// The handoff's key height.
const KEY_HEIGHT: f32 = 56.0;
/// Everything but the keys' rows, at 56 px: header 44, recipient 72,
/// amount 116, note 48, the keys' gaps 24, button 56, five 20 px gaps and
/// the 24 px padding above and below.
const FIXED_HEIGHT: f32 = 44.0 + 72.0 + 116.0 + 48.0 + 24.0 + 56.0 + 5.0 * 20.0 + 48.0;

#[component]
pub fn SendMoney() -> Widget {
    let nav = use_navigator::<Route>();
    let go_home = use_go_home();
    use_back_handler(move || {
        go_home();
        true
    });
    let amount = use_signal(|| money::START.to_string());
    let note = use_signal(String::new);
    let shown = money::display(&amount());

    // While the note is typed, the keyboard covers the pad: leave it out.
    let typing = use_keyboard_inset() > 0.0;
    // Phones shorter than the handoff's 844 px get shorter keys.
    let window = use_window();
    let room = window.size.height - window.safe_area.top - window.safe_area.bottom;
    let key_height = ((room - FIXED_HEIGHT) / 4.0).clamp(44.0, KEY_HEIGHT);

    let press = move |key: Key| amount.set(money::press(&amount.peek(), key));
    let send = move |_| {
        nav.push(Route::Sent {
            amount: money::display(&amount.peek()),
        })
    };

    page(
        ui! {
            Padding(padding: EdgeInsets::all(SCREEN_PADDING), child: Column(
                cross_axis_alignment: CrossAxisAlignment::Stretch,
                spacing: 20,
                children: [
                    {back_header("Send money", move |_| go_home())},
                    {recipient()},
                    {amount_view(&shown)},
                    {note_field(note(), move |s| note.set(s))},
                    Spacer(),
                    if !typing { {keypad(key_height, press)} },
                    {primary_button(&format!("Send ₦{shown}"), send)},
                ],
            ))
        },
        true,
    )
}

fn recipient() -> Widget {
    let change = ui! {
        Container(
            height: 36,
            padding: EdgeInsets::symmetric(14, 0),
            decoration: rounded(NEUTRAL, FULL),
            alignment: Alignment::CENTER,
            child: Text("Change", style: body(13.0, 18.0, 600)),
        )
    };
    ui! {
        Container(
            decoration: card(),
            padding: EdgeInsets::symmetric(16, 14),
            child: Row(spacing: 12, children: [
                {initials(RECIPIENT.initials, 44.0, FULL, 14.0, ACCENT_TINT, ACCENT)},
                Expanded(child: Column(cross_axis_alignment: CrossAxisAlignment::Start, spacing: 2, children: [
                    Text(RECIPIENT.name, style: title()),
                    Text(RECIPIENT.account, style: meta()),
                ])),
                {change},
            ]),
        )
    }
}

fn amount_view(shown: &str) -> Widget {
    ui! {
        Padding(padding: EdgeInsets::symmetric(0, 8), child: Column(spacing: 6, children: [
            Text("Amount", style: meta()),
            Text(
                "₦{shown}",
                style: display(44.0, 52.0, 600, -0.03),
                max_lines: 1,
                soft_wrap: false,
            ),
            Text("Balance {data::BALANCE}", style: meta()),
        ]))
    }
}

fn note_field(note: String, on_changed: impl FnMut(String) + 'static) -> Widget {
    ui! {
        Container(
            height: 48,
            padding: EdgeInsets::symmetric(16, 0),
            decoration: outlined(FULL),
            child: Row(spacing: 10, children: [
                {icon("pencil", 18.0, MUTED)},
                Expanded(child: TextField(
                    value: note,
                    on_changed: on_changed,
                    style: body(15.0, 20.0, 400),
                    decoration: InputDecoration::collapsed("Add a note (optional)")
                        .hint_style(TextStyle::new().color(MUTED)),
                )),
            ]),
        )
    }
}

fn keypad(key_height: f32, press: impl Fn(Key) + Copy + 'static) -> Widget {
    let key = move |k: Key| {
        let face = match k {
            Key::Delete => icon("backspace", 24.0, INK),
            Key::Point => ui! { Text(".", style: display(24.0, 30.0, 500, 0.0)) },
            Key::Digit(d) => ui! { Text(d.to_string(), style: display(24.0, 30.0, 500, 0.0)) },
        };
        let cell = ui! {
            Container(height: key_height, alignment: Alignment::CENTER, child: {face})
        };
        ui! { Expanded(child: {tappable(cell, move |_| press(k))}) }
    };
    ui! {
        Column(cross_axis_alignment: CrossAxisAlignment::Stretch, spacing: 8, children: [
            for row in Key::PAD.chunks(3) {
                Row(spacing: 8, children: [for &k in row { {key(k)} }])
            }
        ])
    }
}
