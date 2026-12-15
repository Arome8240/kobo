use nilk::prelude::*;

use crate::components::relay;
use crate::data::Filter;
use crate::theme::*;

/// All / Money in / Money out.
#[component]
pub fn FilterChips(current: Filter, on_pick: EventHandler<Filter>) -> Widget {
    ui! {
        Row(spacing: 8, children: [
            for f in Filter::ALL {
                FilterChip(filter: f, selected: f == current, on_tap: relay(&on_pick))
            }
        ])
    }
}

/// A 40 px chip: ink when selected, white with a border when not.
#[component]
fn FilterChip(filter: Filter, selected: bool, on_tap: EventHandler<Filter>) -> Widget {
    let (bg, border, fg) = if selected {
        (INK, INK, WHITE)
    } else {
        (SURFACE, BORDER, INK)
    };
    ui! {
        GestureDetector(
            on_tap: move |_| on_tap.call(filter),
            child: Container(
                height: 40,
                padding: EdgeInsets::symmetric(16, 0),
                decoration: rounded(bg, FULL).border(Border::all(border, 1)),
                alignment: Alignment::CENTER,
                child: Text(filter.label(), style: body(14.0, 20.0, 600).color(fg)),
            ),
        )
    }
}
