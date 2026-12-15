//! Kobo on Nilk's mock backend: the navigation and the interactive bits
//! from the handoff. `cargo test`.

use kobo::App;
use nilk::{EventKind, NodeId, NodeKind, PropValue, Size};
use nilk_test::TestApp;

/// The handoff's 390 × 844 screen.
fn app() -> TestApp {
    TestApp::with_window(App::new(), Size::new(390.0, 844.0))
}

/// The tappable view holding the text `text` on the shown screen (the
/// first of several, like Activity's "Money in" label and chip, that is
/// in one).
fn tappable(app: &TestApp, text: &str) -> NodeId {
    let shown = app.text_node(text);
    let candidates = std::iter::once(shown).chain(
        app.backend
            .all(NodeKind::Text)
            .into_iter()
            .filter(|&n| n != shown && app.backend.text(n) == text),
    );
    for mut node in candidates {
        loop {
            if app.backend.listens(node, EventKind::Tap) {
                return node;
            }
            match app.backend.parent(node) {
                Some(p) => node = p,
                None => break,
            }
        }
    }
    panic!("{text:?} isn't in anything tappable")
}

fn tap(app: &mut TestApp, text: &str) {
    let node = tappable(app, text);
    app.tap(node, 1.0, 1.0);
}

/// Taps the tappable view holding the icon `name`.
fn tap_icon(app: &mut TestApp, name: &str) {
    let src = PropValue::Str(format!("asset:icons/{name}.png"));
    let mut node = app
        .backend
        .find(|k, _, p| k == NodeKind::Image && p.get("src") == Some(&src))
        .unwrap_or_else(|| panic!("no icon {name}\n{}", app.tree()));
    while !app.backend.listens(node, EventKind::Tap) {
        node = app.backend.parent(node).expect("in something tappable");
    }
    app.tap(node, 1.0, 1.0);
}

fn shows(app: &TestApp, text: &str) -> bool {
    app.tree().contains(&format!("{text:?}"))
}

#[test]
fn starts_on_home() {
    let app = app();
    for text in [
        "Good morning",
        "Tobi Adeyemi",
        "₦248,500.00",
        "Recent",
        "+₦450,000",
    ] {
        assert!(shows(&app, text), "{text}\n{}", app.tree());
    }
}

#[test]
fn the_tab_bar_switches_screens_and_payments_opens_send_money() {
    let mut app = app();
    tap(&mut app, "Cards");
    assert!(shows(&app, "Monthly limit"));
    tap(&mut app, "Profile");
    assert!(shows(&app, "Your account number"));
    tap(&mut app, "Home");
    assert!(shows(&app, "Good morning"));
    tap(&mut app, "Payments");
    assert!(shows(&app, "Send money"));
    tap_icon(&mut app, "back");
    assert!(shows(&app, "Good morning"));
}

#[test]
fn send_flow_goes_home_after_done() {
    let mut app = app();
    tap(&mut app, "Send");
    assert!(shows(&app, "₦15,000"));
    assert!(shows(&app, "Send ₦15,000"));
    tap(&mut app, "Send ₦15,000");
    assert!(shows(&app, "₦15,000 sent"));
    assert!(shows(&app, "KB-151226-3381"));
    tap(&mut app, "Done");
    assert!(shows(&app, "Good morning"));
    // Back on Home with nothing to pop: Send starts over at 15,000.
    assert!(!app.back());
}

#[test]
fn the_number_pad_edits_the_amount_and_the_send_label() {
    let mut app = app();
    tap(&mut app, "Send");
    tap(&mut app, "5");
    assert!(shows(&app, "₦150,005"));
    assert!(shows(&app, "Send ₦150,005"));
    tap_icon(&mut app, "backspace");
    tap_icon(&mut app, "backspace");
    assert!(shows(&app, "₦1,500"));
    tap(&mut app, ".");
    tap(&mut app, ".");
    tap(&mut app, "2");
    tap(&mut app, "5");
    tap(&mut app, "9");
    assert!(shows(&app, "₦1,500.25"), "{}", app.tree());
    tap(&mut app, "Send ₦1,500.25");
    assert!(shows(&app, "₦1,500.25 sent"));
}

#[test]
fn seven_digits_at_most_before_the_point() {
    let mut app = app();
    tap(&mut app, "Send");
    for d in ["1", "2", "3", "4"] {
        tap(&mut app, d);
    }
    assert!(shows(&app, "₦1,500,012"));
}

#[test]
fn androids_back_goes_home_from_pushed_screens() {
    let mut app = app();
    tap(&mut app, "Cards");
    tap(&mut app, "Payments");
    assert!(app.back());
    assert!(shows(&app, "Good morning"), "back to Home, not Cards");
    tap(&mut app, "Profile");
    assert!(app.back(), "from Profile to Home");
    assert!(shows(&app, "Good morning"));
}

#[test]
fn see_all_and_statements_open_activity_and_back_goes_home() {
    let mut app = app();
    tap(&mut app, "See all");
    assert!(shows(&app, "December so far"));
    tap_icon(&mut app, "back");
    assert!(shows(&app, "Good morning"));

    tap(&mut app, "Profile");
    tap(&mut app, "Statements");
    assert!(shows(&app, "December so far"));
    tap_icon(&mut app, "back");
    assert!(shows(&app, "Good morning"));
}

#[test]
fn activity_filters_and_hides_empty_days() {
    let mut app = app();
    tap(&mut app, "See all");
    for text in [
        "TODAY",
        "YESTERDAY",
        "13 DEC",
        "12 DEC",
        "Salary",
        "Electricity",
    ] {
        assert!(shows(&app, text), "{text}");
    }
    tap(&mut app, "Money in");
    assert!(shows(&app, "TODAY") && shows(&app, "Salary"));
    for text in ["YESTERDAY", "13 DEC", "12 DEC", "Ada Okafor", "Groceries"] {
        assert!(!shows(&app, text), "{text} is money out");
    }
    tap(&mut app, "Money out");
    assert!(!shows(&app, "TODAY") && !shows(&app, "Salary"));
    assert!(shows(&app, "YESTERDAY") && shows(&app, "Airtime top-up"));
    tap(&mut app, "All");
    assert!(shows(&app, "TODAY") && shows(&app, "Airtime top-up"));
}

#[test]
fn freezing_the_card_changes_its_tag_and_hint_and_survives_tab_switches() {
    let mut app = app();
    tap(&mut app, "Cards");
    assert!(shows(&app, "Virtual debit"));
    assert!(shows(&app, "Pause it if it goes missing"));
    tap(&mut app, "Freeze card");
    assert!(shows(&app, "Frozen"));
    assert!(shows(&app, "All payments are paused"));
    tap(&mut app, "Home");
    tap(&mut app, "Cards");
    assert!(shows(&app, "Frozen"), "still frozen");
    tap(&mut app, "Freeze card");
    assert!(shows(&app, "Virtual debit"));
}

#[test]
fn the_note_field_is_a_collapsed_styled_field() {
    let mut app = app();
    tap(&mut app, "Send");
    let field = app.field(0);
    let prop = |name| app.backend.prop(field, name).cloned();
    assert_eq!(
        prop("hint"),
        Some(PropValue::Str("Add a note (optional)".into()))
    );
    assert_eq!(prop("collapsed"), Some(PropValue::Bool(true)));
    assert_eq!(prop("font_family"), Some(PropValue::Str("Inter".into())));
    assert_eq!(prop("font_size"), Some(PropValue::Float(15.0)));
    app.type_text(field, "Rent");
    assert!(shows(&app, "Send ₦15,000"));
}

#[test]
fn the_keypad_steps_aside_for_the_keyboard() {
    let mut app = app();
    tap(&mut app, "Send");
    assert!(shows(&app, "7"));
    app.show_keyboard(300.0);
    assert!(!shows(&app, "7"), "no pad under the keyboard");
    assert!(shows(&app, "Send ₦15,000"));
    app.hide_keyboard();
    assert!(shows(&app, "7"));
}
