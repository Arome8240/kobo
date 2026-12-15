//! `/`: Home, Cards or Profile, over the tab bar.

use nilk::prelude::*;

use crate::components::{Screen, TabBar};
use crate::tabs::{CardsTab, HomeTab, ProfileTab};
use crate::{Tab, use_kobo};

/// The tabs are one page, so switching them is instant rather than a
/// screen sliding in. Android's back goes to Home from the other tabs.
#[component]
pub fn Page() -> Widget {
    let kobo = use_kobo();
    let tab = (kobo.tab)();
    use_back_handler(move || {
        let away = kobo.tab.peek() != Tab::Home;
        if away {
            kobo.tab.set(Tab::Home);
        }
        away
    });
    let content = match tab {
        Tab::Home => ui! { HomeTab() },
        Tab::Cards => ui! { CardsTab() },
        Tab::Profile => ui! { ProfileTab() },
    };
    ui! {
        Screen(child: Column(cross_axis_alignment: CrossAxisAlignment::Stretch, children: [
            Expanded(child: {content}),
            TabBar(current: tab),
        ]))
    }
}
