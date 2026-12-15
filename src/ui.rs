//! Pieces the screens share: icons, avatars, buttons, the switch, the back
//! header and the bottom tab bar.

use nilk::prelude::*;

use crate::theme::*;
use crate::{Route, Tab, use_kobo};

/// An icon from `assets/icons/` (rendered from the handoff's SVGs), tinted.
pub fn icon(name: &str, size: f32, color: Color) -> Widget {
    Image::asset(format!("icons/{name}.png"))
        .width(size)
        .height(size)
        .color(color)
        .into()
}

/// A circle (or rounded square) with initials in it.
pub fn initials(
    text: &str,
    size: f32,
    radius: f32,
    font_size: f32,
    bg: Color,
    fg: Color,
) -> Widget {
    ui! {
        Container(
            width: size,
            height: size,
            decoration: rounded(bg, radius),
            alignment: Alignment::CENTER,
            child: Text(text, style: body(font_size, font_size * 1.25, 700).color(fg)),
        )
    }
}

/// A square tile with an icon in it.
pub fn icon_tile(
    name: &str,
    size: f32,
    icon_size: f32,
    radius: f32,
    bg: Color,
    fg: Color,
) -> Widget {
    ui! {
        Container(
            width: size,
            height: size,
            decoration: rounded(bg, radius),
            alignment: Alignment::CENTER,
            child: {icon(name, icon_size, fg)},
        )
    }
}

/// A tap target around `child`.
pub fn tappable(child: impl Into<Widget>, on_tap: impl FnMut(TapEvent) + 'static) -> Widget {
    GestureDetector::new().on_tap(on_tap).child(child).into()
}

/// The 44 px round white button with a border and an icon.
pub fn round_button(name: &str, on_tap: impl FnMut(TapEvent) + 'static) -> Widget {
    let button = ui! {
        Container(
            width: 44,
            height: 44,
            decoration: outlined(FULL),
            alignment: Alignment::CENTER,
            child: {icon(name, 20.0, INK)},
        )
    };
    tappable(button, on_tap)
}

/// The 56 px accent button.
pub fn primary_button(label: &str, on_tap: impl FnMut(TapEvent) + 'static) -> Widget {
    let button = ui! {
        Container(
            height: 56,
            decoration: rounded(ACCENT, FULL),
            alignment: Alignment::CENTER,
            child: Text(label, style: body(17.0, 22.0, 600).color(WHITE), max_lines: 1),
        )
    };
    tappable(button, on_tap)
}

/// The 52 px white button with a border, an icon and a label.
pub fn secondary_button(
    label: &str,
    icon_name: &str,
    color: Color,
    on_tap: impl FnMut(TapEvent) + 'static,
) -> Widget {
    let button = ui! {
        Container(
            height: 52,
            decoration: outlined(FULL),
            alignment: Alignment::CENTER,
            child: Row(
                main_axis_size: MainAxisSize::Min,
                spacing: 8,
                children: [
                    {icon(icon_name, 18.0, color)},
                    Text(label, style: body(16.0, 20.0, 600).color(color)),
                ],
            ),
        )
    };
    tappable(button, on_tap)
}

/// A 1 px divider line.
pub fn divider() -> Widget {
    ui! { Container(height: 1, color: DIVIDER) }
}

/// The 52 × 32 switch: `on_color` track when on, the knob at that end.
pub fn switch(on: bool, on_color: Color) -> Widget {
    let knob = ui! {
        Container(
            width: 26,
            height: 26,
            decoration: rounded(WHITE, FULL).box_shadow([BoxShadow::new()
                .color(Color::new(0x3300_0000))
                .offset(Offset::new(0, 1))
                .blur_radius(3)]),
        )
    };
    ui! {
        Container(
            width: 52,
            height: 32,
            padding: EdgeInsets::all(3),
            decoration: rounded(if on { on_color } else { SWITCH_OFF }, FULL),
            alignment: if on { Alignment::CENTER_RIGHT } else { Alignment::CENTER_LEFT },
            child: {knob},
        )
    }
}

/// A screen's title row with the round back button.
pub fn back_header(title: &str, on_back: impl FnMut(TapEvent) + 'static) -> Widget {
    ui! {
        Row(spacing: 12, children: [
            {round_button("back", on_back)},
            Text(title, style: display(20.0, 26.0, 600, 0.0)),
        ])
    }
}

/// The light background, padded out of the status bar (and, with
/// `bottom`, the gesture bar).
pub fn page(child: impl Into<Widget>, bottom: bool) -> Widget {
    let safe = use_safe_area();
    ui! {
        Container(
            color: BACKGROUND,
            padding: EdgeInsets::only(0, safe.top, 0, if bottom { safe.bottom } else { 0.0 }),
            child: {child.into()},
        )
    }
}

/// The bottom tab bar of Home, Cards and Profile. Payments opens Send
/// money.
#[component]
pub fn TabBar(current: Tab) -> Widget {
    let kobo = use_kobo();
    let nav = use_navigator::<Route>();
    let safe = use_safe_area();
    let item = move |label: &'static str, icon_name: &'static str, tab: Option<Tab>| {
        let selected = tab == Some(current);
        let color = if selected { ACCENT } else { MUTED };
        let weight = if selected { 700 } else { 500 };
        let content = ui! {
            Container(
                height: 48,
                padding: EdgeInsets::only(0, 4, 0, 0),
                child: Column(spacing: 4, children: [
                    {icon(icon_name, 22.0, color)},
                    Text(label, style: body(12.0, 16.0, weight).color(color)),
                ]),
            )
        };
        tappable(content, move |_| match tab {
            Some(tab) => kobo.tab.set(tab),
            None => nav.push(Route::Send),
        })
    };
    // The top border is its own line: iOS draws a one-sided border as a box.
    ui! {
        Column(cross_axis_alignment: CrossAxisAlignment::Stretch, children: [
            Container(height: 1, color: BORDER),
            Container(
                color: SURFACE,
                padding: EdgeInsets::only(8, 8, 8, 16.0 + safe.bottom),
                // Four equal items: where space-around puts the handoff's
                // four 64 px ones.
                child: Row(children: [
                    Expanded(child: {item("Home", "home", Some(Tab::Home))}),
                    Expanded(child: {item("Cards", "card", Some(Tab::Cards))}),
                    Expanded(child: {item("Payments", "arrow-up-right", None)}),
                    Expanded(child: {item("Profile", "user", Some(Tab::Profile))}),
                ]),
            ),
        ])
    }
}
