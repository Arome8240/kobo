//! Kobo, a simple banking app: six screens from the design handoff.
//!
//! A stack of [`Route`]s: the tabbed main screen (Home, Cards, Profile,
//! with the tab bar), and Send money, Transfer sent and Activity pushed on
//! top of it.

use nilk::prelude::*;

pub mod data;
pub mod money;
pub mod screens;
pub mod theme;
pub mod ui;

/// The tab bar's screens. (Its Payments item opens Send money.)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Home,
    Cards,
    Profile,
}

/// The screens on the stack.
#[derive(Clone, Debug, PartialEq)]
pub enum Route {
    /// Home, Cards or Profile, with the tab bar.
    Main,
    Send,
    /// After sending: the amount as shown, like `15,000`.
    Sent {
        amount: String,
    },
    Activity,
}

/// The card's switches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardControls {
    pub frozen: bool,
    pub online: bool,
    pub contactless: bool,
}

impl Default for CardControls {
    fn default() -> Self {
        CardControls {
            frozen: false,
            online: true,
            contactless: true,
        }
    }
}

/// State every screen can reach: the selected tab and the card's switches
/// (kept here so they survive switching tabs).
#[derive(Clone, Copy)]
pub struct Kobo {
    pub tab: Signal<Tab>,
    pub card: Signal<CardControls>,
}

pub fn use_kobo() -> Kobo {
    use_context::<Kobo>().expect("inside App")
}

/// Back to Home: its tab, with nothing pushed on top. Send money, Transfer
/// sent and Activity all go back here (their back button, Done, and
/// Android's back).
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
    let tab = use_signal(Tab::default);
    let card = use_signal(CardControls::default);
    provide_context(Kobo { tab, card });
    ui! {
        Navigator(initial: Route::Main, header: false, builder: |route: &Route| match route {
            Route::Main => ui! { screens::Main() },
            Route::Send => ui! { screens::send::SendMoney() },
            Route::Sent { amount } => ui! { screens::sent::TransferSent(amount: amount.clone()) },
            Route::Activity => ui! { screens::activity::Activity() },
        })
    }
}

#[cfg(target_os = "android")]
nilk_android::export_app!(App);

#[cfg(target_os = "ios")]
nilk_ios::export_app!(App);
