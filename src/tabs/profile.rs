use nilk::prelude::*;

use crate::components::profile::{AccountNumber, ProfileHeader, SettingsList};
use crate::components::{SecondaryButton, TabContent};
use crate::theme::*;

/// Who you are, your account number, settings and Log out.
#[component]
pub fn ProfileTab() -> Widget {
    ui! {
        TabContent(gap: 20.0_f32, children: [
            Text("Profile", style: display(28.0, 34.0, 600, -0.02)),
            ProfileHeader(),
            AccountNumber(),
            SettingsList(),
            // Logging out isn't part of the handoff.
            SecondaryButton(label: "Log out", icon: "logout", color: DANGER, on_tap: |_| {}),
        ])
    }
}
