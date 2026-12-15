//! Send money's components.

mod amount_display;
mod keypad;
mod note_field;
mod recipient_card;

pub use amount_display::AmountDisplay;
pub use keypad::{KEY_HEIGHT, Keypad};
pub use note_field::NoteField;
pub use recipient_card::RecipientCard;
