use nilk::prelude::*;

use crate::components::{Avatar, Card};
use crate::data::{self, Direction, Filter, Line, Transaction};
use crate::theme::*;

/// The transactions `filter` shows, under their days.
#[component]
pub fn ActivityList(filter: Filter) -> Widget {
    ui! {
        Card(padding: EdgeInsets::symmetric(16, 4), child: Column(
            cross_axis_alignment: CrossAxisAlignment::Stretch,
            children: [
                for line in data::activity(filter) {
                    {match line {
                        Line::Day(day) => ui! { DayHeader(day: day) },
                        Line::Row(t) => ui! { ActivityRow(transaction: t) },
                    }}
                }
            ],
        ))
    }
}

/// A day's header, like `13 DEC`.
#[component]
fn DayHeader(day: String) -> Widget {
    ui! {
        Padding(padding: EdgeInsets::only(0, 14, 0, 4), child: Text(
            day,
            style: body(12.0, 16.0, 600).letter_spacing(0.04 * 12.0).color(MUTED),
        ))
    }
}

/// One transaction: initials tile, name and meta, amount.
#[component]
fn ActivityRow(transaction: &'static Transaction) -> Widget {
    let t = transaction;
    let amount_color = if t.direction == Direction::In {
        POSITIVE
    } else {
        INK
    };
    ui! {
        Padding(padding: EdgeInsets::symmetric(0, 10), child: Row(spacing: 12, children: [
            Avatar(initials: t.initials, size: 40.0_f32, radius: 12.0_f32, font_size: 12.0_f32, bg: t.tile_bg, fg: t.tile_fg),
            Expanded(child: Column(cross_axis_alignment: CrossAxisAlignment::Start, spacing: 2, children: [
                Text(t.name, style: title()),
                Text(t.meta, style: meta()),
            ])),
            Text(t.amount, style: title().color(amount_color)),
        ]))
    }
}
