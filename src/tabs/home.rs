use nilk::prelude::*;

use crate::components::TabContent;
use crate::components::home::{BalanceCard, Greeting, QuickActions, RecentActivity};

/// Greeting, balance, quick actions and recent activity.
#[component]
pub fn HomeTab() -> Widget {
    ui! {
        TabContent(gap: 24.0_f32, children: [
            Greeting(),
            BalanceCard(),
            QuickActions(),
            RecentActivity(),
        ])
    }
}
