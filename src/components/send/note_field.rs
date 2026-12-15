use nilk::prelude::*;

use crate::components::Icon;
use crate::theme::*;

/// The pill-shaped note field: a collapsed `TextField` in a box of its own.
#[component]
pub fn NoteField(value: String, on_changed: EventHandler<String>) -> Widget {
    ui! {
        Container(
            height: 48,
            padding: EdgeInsets::symmetric(16, 0),
            decoration: outlined(FULL),
            child: Row(spacing: 10, children: [
                Icon(name: "pencil", size: 18.0_f32, color: MUTED),
                Expanded(child: TextField(
                    value: value,
                    on_changed: move |s| on_changed.call(s),
                    style: body(15.0, 20.0, 400),
                    decoration: InputDecoration::collapsed("Add a note (optional)")
                        .hint_style(TextStyle::new().color(MUTED)),
                )),
            ]),
        )
    }
}
