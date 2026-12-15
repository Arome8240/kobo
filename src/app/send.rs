//! `/send`: Send money.

use nilk::prelude::*;

use crate::components::send::{AmountDisplay, KEY_HEIGHT, Keypad, NoteField, RecipientCard};
use crate::components::{BackHeader, PrimaryButton, Screen};
use crate::money;
use crate::theme::*;
use crate::{Route, use_go_home};

/// Everything but the keys' rows, at 56 px keys: header 44, recipient 72,
/// amount 116, note 48, the keys' gaps 24, button 56, five 20 px gaps and
/// the 24 px padding above and below.
const FIXED_HEIGHT: f32 = 44.0 + 72.0 + 116.0 + 48.0 + 24.0 + 56.0 + 5.0 * 20.0 + 48.0;

#[component]
pub fn Page() -> Widget {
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

    // Transfer sent takes Send money's place, so back from it goes home.
    let send = move |_| {
        nav.replace(Route::SentAmount {
            amount: money::display(&amount.peek()),
        })
    };
    ui! {
        Screen(bottom_inset: true, child: Padding(
            padding: EdgeInsets::all(SCREEN_PADDING),
            child: Column(cross_axis_alignment: CrossAxisAlignment::Stretch, spacing: 20, children: [
                BackHeader(title: "Send money", on_back: move |_| go_home()),
                RecipientCard(),
                AmountDisplay(amount: shown.clone()),
                NoteField(value: note(), on_changed: move |s| note.set(s)),
                Spacer(),
                if !typing {
                    Keypad(
                        key_height: key_height,
                        on_key: move |key| amount.set(money::press(&amount.peek(), key)),
                    )
                },
                PrimaryButton(label: "Send ₦{shown}", on_tap: send),
            ]),
        ))
    }
}
