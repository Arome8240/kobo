//! The six screens. Home, Cards and Profile share [`Main`], which adds the
//! tab bar; the others are pushed over it.

use nilk::prelude::*;

use crate::theme::*;
use crate::ui::{TabBar, page};
use crate::{Tab, use_kobo};

pub mod activity;
pub mod cards;
pub mod home;
pub mod profile;
pub mod send;
pub mod sent;

/// The selected tab's screen above the tab bar. Android's back goes to
/// Home from the other tabs.
#[component]
pub fn Main() -> Widget {
    let kobo = use_kobo();
    let tab = (kobo.tab)();
    use_back_handler(move || {
        let away = kobo.tab.peek() != Tab::Home;
        if away {
            kobo.tab.set(Tab::Home);
        }
        away
    });
    let screen = match tab {
        Tab::Home => ui! { home::Home() },
        Tab::Cards => ui! { cards::Cards() },
        Tab::Profile => ui! { profile::Profile() },
    };
    page(
        ui! {
            Column(cross_axis_alignment: CrossAxisAlignment::Stretch, children: [
                Expanded(child: {screen}),
                TabBar(current: tab),
            ])
        },
        false,
    )
}

/// A tab's content: scrolling, padded 24 24 8, its sections `gap` apart.
pub fn tab_content(gap: f32, children: Vec<Widget>) -> Widget {
    ui! {
        SingleChildScrollView(
            padding: EdgeInsets::only(SCREEN_PADDING, SCREEN_PADDING, SCREEN_PADDING, 8),
            child: Column(
                cross_axis_alignment: CrossAxisAlignment::Stretch,
                spacing: gap,
                children: [for child in children { {child} }],
            ),
        )
    }
}
