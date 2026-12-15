use nilk::prelude::*;

/// An icon from `assets/icons/` (rendered from the handoff's SVGs), tinted
/// `color`.
#[component]
pub fn Icon(name: String, size: f32, color: Color) -> Widget {
    Image::asset(format!("icons/{name}.png"))
        .width(size)
        .height(size)
        .color(color)
        .into()
}
