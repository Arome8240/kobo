use nilk::prelude::*;

use crate::theme::*;

/// A 1 px line. (A one-sided border would draw as a box on iOS.)
#[component]
pub fn Divider(#[props(default = DIVIDER)] color: Color) -> Widget {
    ui! { Container(height: 1, color: color) }
}
