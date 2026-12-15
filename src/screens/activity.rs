//! Activity: December's money in and out, filter chips, and transactions
//! grouped by day.

use nilk::prelude::*;

use crate::data::{self, Direction, Filter, Line, Transaction};
use crate::theme::*;
use crate::ui::*;
use crate::use_go_home;

#[component]
pub fn Activity() -> Widget {
    let go_home = use_go_home();
    use_back_handler(move || {
        go_home();
        true
    });
    let filter = use_signal(Filter::default);
    let safe = use_safe_area();
    page(
        ui! {
            SingleChildScrollView(
                padding: EdgeInsets::only(
                    SCREEN_PADDING,
                    SCREEN_PADDING,
                    SCREEN_PADDING,
                    SCREEN_PADDING + safe.bottom,
                ),
                child: Column(cross_axis_alignment: CrossAxisAlignment::Stretch, spacing: 20, children: [
                    {back_header("Activity", move |_| go_home())},
                    {summary()},
                    {chips(filter(), move |f| filter.set(f))},
                    {list(filter())},
                ]),
            )
        },
        false,
    )
}

fn summary() -> Widget {
    let figure = |label: &str, amount: &str, color: Color| {
        ui! {
            Expanded(child: Column(cross_axis_alignment: CrossAxisAlignment::Start, spacing: 4, children: [
                Text(label, style: meta()),
                Text(amount, style: display(22.0, 28.0, 600, 0.0).color(color)),
            ]))
        }
    };
    let bar = |flex: f32, color: Color| {
        ui! { Expanded(flex: flex, child: Container(height: 8, decoration: rounded(color, FULL))) }
    };
    ui! {
        Container(
            decoration: card(),
            padding: EdgeInsets::all(20),
            child: Column(cross_axis_alignment: CrossAxisAlignment::Stretch, spacing: 16, children: [
                Text("December so far", style: body(13.0, 18.0, 600).color(MUTED)),
                Row(spacing: 16, children: [
                    {figure("Money in", "₦450,000", POSITIVE)},
                    {figure("Money out", "₦39,450", INK)},
                ]),
                Row(spacing: 4, children: [{bar(92.0, POSITIVE)}, {bar(8.0, INK)}]),
            ]),
        )
    }
}

fn chips(current: Filter, pick: impl Fn(Filter) + Copy + 'static) -> Widget {
    let chip = move |f: Filter| {
        let on = f == current;
        let chip = ui! {
            Container(
                height: 40,
                padding: EdgeInsets::symmetric(16, 0),
                decoration: rounded(if on { INK } else { SURFACE }, FULL)
                    .border(Border::all(if on { INK } else { BORDER }, 1)),
                alignment: Alignment::CENTER,
                child: Text(f.label(), style: body(14.0, 20.0, 600).color(if on { WHITE } else { INK })),
            )
        };
        tappable(chip, move |_| pick(f))
    };
    ui! {
        Row(spacing: 8, children: [for f in Filter::ALL { {chip(f)} }])
    }
}

fn list(filter: Filter) -> Widget {
    ui! {
        Container(
            decoration: card(),
            padding: EdgeInsets::symmetric(16, 4),
            child: Column(cross_axis_alignment: CrossAxisAlignment::Stretch, children: [
                for line in data::activity(filter) { {line_view(line)} }
            ]),
        )
    }
}

fn line_view(line: Line) -> Widget {
    match line {
        Line::Day(day) => ui! {
            Padding(padding: EdgeInsets::only(0, 14, 0, 4), child: Text(
                day,
                style: body(12.0, 16.0, 600).letter_spacing(0.04 * 12.0).color(MUTED),
            ))
        },
        Line::Row(t) => row(t),
    }
}

fn row(t: &Transaction) -> Widget {
    let amount_color = if t.direction == Direction::In {
        POSITIVE
    } else {
        INK
    };
    ui! {
        Padding(padding: EdgeInsets::symmetric(0, 10), child: Row(spacing: 12, children: [
            {initials(t.initials, 40.0, 12.0, 12.0, t.tile_bg, t.tile_fg)},
            Expanded(child: Column(cross_axis_alignment: CrossAxisAlignment::Start, spacing: 2, children: [
                Text(t.name, style: title()),
                Text(t.meta, style: meta()),
            ])),
            Text(t.amount, style: title().color(amount_color)),
        ]))
    }
}
