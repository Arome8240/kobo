//! Kobo, a simple banking app: six screens from the design handoff.
//!
//! Pages are files in `src/app` (file-based routing):
//!
//! ```text
//! src/app/_layout.rs          the app's state, for every page
//! src/app/index.rs            /                Home, Cards, Profile + tab bar
//! src/app/send.rs             /send            Send money
//! src/app/sent/[amount].rs    /sent/15,000     Transfer sent
//! src/app/activity.rs         /activity        Activity
//! ```
//!
//! Components are in `src/components`: shared ones at the top, each
//! screen's own in a folder named after it. The tabs' screens are in
//! `src/tabs`.

use nilk::prelude::*;

pub mod components;
pub mod data;
pub mod money;
pub mod tabs;
pub mod theme;

nilk::routes!();

/// The tab bar's screens. (Its Payments item opens Send money.)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Home,
    Cards,
    Profile,
}

/// The card's switches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardSettings {
    pub frozen: bool,
    pub online: bool,
    pub contactless: bool,
}

impl Default for CardSettings {
    fn default() -> Self {
        CardSettings {
            frozen: false,
            online: true,
            contactless: true,
        }
    }
}

/// State every page can reach (from `app/_layout.rs`): the selected tab
/// and the card's switches, kept here so they outlast a tab switch.
#[derive(Clone, Copy)]
pub struct Kobo {
    pub tab: Signal<Tab>,
    pub card: Signal<CardSettings>,
}

pub fn use_kobo() -> Kobo {
    use_context::<Kobo>().expect("inside app/_layout.rs")
}

/// Back to Home: its tab, with nothing over it. Send money, Transfer sent
/// and Activity all go back here (their back button, Done, and Android's
/// back).
pub fn use_go_home() -> impl Fn() + Copy + 'static {
    let kobo = use_kobo();
    let nav = use_navigator::<Route>();
    move || {
        kobo.tab.set(Tab::Home);
        nav.pop_to_root();
    }
}

#[component]
pub fn App() -> Widget {
    ui! { Router() }
}

#[cfg(target_os = "android")]
nilk_android::export_app!(App);

#[cfg(target_os = "ios")]
nilk_ios::export_app!(App);
