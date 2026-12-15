//! `/activity`: December's money in and out, and the transactions.

use nilk::prelude::*;

use crate::components::activity::{ActivityList, FilterChips, MonthSummary};
use crate::components::{BackHeader, Screen};
use crate::data::Filter;
use crate::theme::*;
use crate::use_go_home;

#[component]
pub fn Page() -> Widget {
    let go_home = use_go_home();
    use_back_handler(move || {
        go_home();
        true
    });
    let filter = use_signal(Filter::default);
    let safe = use_safe_area();
    ui! {
        Screen(child: SingleChildScrollView(
            padding: EdgeInsets::only(
                SCREEN_PADDING,
                SCREEN_PADDING,
                SCREEN_PADDING,
                SCREEN_PADDING + safe.bottom,
            ),
            child: Column(cross_axis_alignment: CrossAxisAlignment::Stretch, spacing: 20, children: [
                BackHeader(title: "Activity", on_back: move |_| go_home()),
                MonthSummary(),
                FilterChips(current: filter(), on_pick: move |f| filter.set(f)),
                ActivityList(filter: filter()),
            ]),
        ))
    }
}
