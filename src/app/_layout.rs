//! Wraps the whole router: the app's state, for every page.

use nilk::prelude::*;

use crate::{CardSettings, Kobo, Tab};

#[component]
pub fn Layout(children: Widget) -> Widget {
    let tab = use_signal(Tab::default);
    let card = use_signal(CardSettings::default);
    provide_context(Kobo { tab, card });
    children.clone()
}
