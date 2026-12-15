use nilk::prelude::*;

use crate::components::{Avatar, Card, Divider, IconTile};
use crate::data::{self, Direction, Tile, Transaction};
use crate::theme::*;

/// The Recent card: four transactions, and See all for Activity.
#[component]
pub fn RecentActivity() -> Widget {
    ui! {
        Card(padding: EdgeInsets::symmetric(16, 8), child: Column(
            cross_axis_alignment: CrossAxisAlignment::Stretch,
            spacing: 4,
            children: [
                Row(main_axis_alignment: MainAxisAlignment::SpaceBetween, children: [
                    Text("Recent", style: display(17.0, 22.0, 600, 0.0)),
                    Link(href: "/activity", child: Container(
                        height: 44,
                        alignment: Alignment::CENTER_RIGHT,
                        child: Text("See all", style: body(14.0, 20.0, 600).color(ACCENT)),
                    )),
                ]),
                Column(cross_axis_alignment: CrossAxisAlignment::Stretch, children: [
                    for t in data::recent() { RecentRow(transaction: t) }
                ]),
            ],
        ))
    }
}

/// One transaction, with the divider above it (the first one too).
#[component]
fn RecentRow(transaction: &'static Transaction) -> Widget {
    let t = transaction;
    let tile = match t.home_tile {
        Tile::Icon(name) => ui! {
            IconTile(icon: name, size: 40.0_f32, icon_size: 18.0_f32, radius: 12.0_f32, bg: t.tile_bg, fg: t.tile_fg)
        },
        Tile::Initials(text) => ui! {
            Avatar(initials: text, size: 40.0_f32, radius: 12.0_f32, font_size: 12.0_f32, bg: t.tile_bg, fg: t.tile_fg)
        },
    };
    let amount_color = if t.direction == Direction::In {
        POSITIVE
    } else {
        INK
    };
    ui! {
        Column(cross_axis_alignment: CrossAxisAlignment::Stretch, children: [
            Divider(),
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
