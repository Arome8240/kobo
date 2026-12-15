use nilk::prelude::*;

use crate::data;
use crate::theme::*;

/// The virtual debit card: accent, or `#4A4A46` and tagged Frozen.
#[component]
pub fn BankCard(frozen: bool) -> Widget {
    let faint = white(0.75);
    // The two rings: a 260 px square 90 px past the right edge and 70 px
    // above the top, clipped by the card.
    ui! {
        ClipRRect(border_radius: BorderRadius::circular(CARD_RADIUS), child: Container(
            height: 214,
            color: if frozen { FROZEN } else { ACCENT },
            child: Stack(fit: StackFit::Expand, children: [
                Positioned(right: -90, top: -70, width: 260, height: 260, child: Stack(
                    alignment: Alignment::CENTER,
                    children: [Ring(size: 257.5_f32), Ring(size: 181.5_f32)],
                )),
                Padding(padding: EdgeInsets::all(22), child: Column(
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
                )),
            ]),
        ))
    }
}

/// A faint 1.5 px ring.
#[component]
fn Ring(size: f32) -> Widget {
    ui! {
        Container(
            width: size,
            height: size,
            decoration: BoxDecoration::new()
                .shape(BoxShape::Circle)
                .border(Border::all(white(0.14), 1.5)),
        )
    }
}
