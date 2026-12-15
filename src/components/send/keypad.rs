use nilk::prelude::*;

use crate::components::{Icon, relay};
use crate::money::Key;
use crate::theme::*;

/// The handoff's key height.
pub const KEY_HEIGHT: f32 = 56.0;

/// The number pad: 1-9, point, 0, delete, in rows of three.
#[component]
pub fn Keypad(on_key: EventHandler<Key>, #[props(default = KEY_HEIGHT)] key_height: f32) -> Widget {
    ui! {
        Column(cross_axis_alignment: CrossAxisAlignment::Stretch, spacing: 8, children: [
            for row in Key::PAD.chunks(3) {
                Row(spacing: 8, children: [
                    for &key in row {
                        Expanded(child: KeypadKey(
                            value: key,
                            height: key_height,
                            on_press: relay(&on_key),
                        ))
                    }
                ])
            }
        ])
    }
}

/// One key: a digit or the point in Space Grotesk, or the delete icon.
#[component]
fn KeypadKey(value: Key, height: f32, on_press: EventHandler<Key>) -> Widget {
    let face = match value {
        Key::Delete => ui! { Icon(name: "backspace", size: 24.0_f32, color: INK) },
        Key::Point => ui! { Text(".", style: display(24.0, 30.0, 500, 0.0)) },
        Key::Digit(d) => ui! { Text(d.to_string(), style: display(24.0, 30.0, 500, 0.0)) },
    };
    ui! {
        GestureDetector(
            on_tap: move |_| on_press.call(value),
            child: Container(height: height, alignment: Alignment::CENTER, child: {face}),
        )
    }
}
