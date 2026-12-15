//! Kobo's components. The ones here are shared by every screen; each
//! screen's own are in the folder named after it.

pub mod activity;
pub mod cards;
pub mod home;
pub mod profile;
pub mod send;
pub mod sent;

mod avatar;
mod back_header;
mod card;
mod divider;
mod icon;
mod icon_tile;
mod primary_button;
mod round_button;
mod screen;
mod secondary_button;
mod switch;
mod tab_bar;
mod tab_content;

pub use avatar::Avatar;
pub use back_header::BackHeader;
pub use card::Card;
pub use divider::Divider;
pub use icon::Icon;
pub use icon_tile::IconTile;
pub use primary_button::PrimaryButton;
pub use round_button::RoundButton;
pub use screen::Screen;
pub use secondary_button::SecondaryButton;
pub use switch::Switch;
pub use tab_bar::TabBar;
pub use tab_content::TabContent;

/// Passes a component's handler on to a child, as the closure its prop
/// takes. (`ui!`'s `for` bodies can't hold the `let` that clones it.)
use nilk::EventHandler;

pub fn relay<T: 'static>(handler: &EventHandler<T>) -> impl FnMut(T) + 'static {
    let handler = handler.clone();
    move |value| handler.call(value)
}
