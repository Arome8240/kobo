use nilk::prelude::*;

use crate::theme::*;

/// A tab's content: scrolling, padded 24 24 8, its sections `gap` apart.
#[component]
pub fn TabContent(gap: f32, children: Vec<Widget>) -> Widget {
    ui! {
        SingleChildScrollView(
            padding: EdgeInsets::only(SCREEN_PADDING, SCREEN_PADDING, SCREEN_PADDING, 8),
            child: Column(
                cross_axis_alignment: CrossAxisAlignment::Stretch,
                spacing: gap,
                children: [for child in children.iter() { {child.clone()} }],
            ),
        )
    }
}
