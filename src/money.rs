//! The Send money number pad: the amount as typed, and how it is shown.

/// A number pad key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Digit(char),
    Point,
    Delete,
}

impl Key {
    /// The pad's twelve keys, in order: 1-9, then point, 0, delete.
    pub const PAD: [Key; 12] = [
        Key::Digit('1'),
        Key::Digit('2'),
        Key::Digit('3'),
        Key::Digit('4'),
        Key::Digit('5'),
        Key::Digit('6'),
        Key::Digit('7'),
        Key::Digit('8'),
        Key::Digit('9'),
        Key::Point,
        Key::Digit('0'),
        Key::Delete,
    ];
}

/// At most this many digits before the point.
pub const MAX_WHOLE_DIGITS: usize = 7;
/// At most this many after it.
pub const MAX_DECIMALS: usize = 2;
/// The amount the pad starts at.
pub const START: &str = "15000";

/// The amount after pressing `key`: digits append (a lone `0` is
/// replaced), one point, at most 2 decimals and 7 digits before the point;
/// delete removes the last character.
pub fn press(amount: &str, key: Key) -> String {
    let mut a = amount.to_owned();
    match key {
        Key::Delete => {
            a.pop();
        }
        Key::Point => {
            if !a.contains('.') {
                if a.is_empty() {
                    a.push('0');
                }
                a.push('.');
            }
        }
        Key::Digit(d) => {
            match a.find('.') {
                Some(dot) if a.len() - dot > MAX_DECIMALS => return a,
                None if a.len() >= MAX_WHOLE_DIGITS => return a,
                _ => {}
            }
            if a == "0" {
                a.clear();
            }
            a.push(d);
        }
    }
    a
}

/// `amount` with thousands commas, as shown after the ₦: `15000` is
/// `15,000`, `1234.5` is `1,234.5`, nothing typed is `0`.
pub fn display(amount: &str) -> String {
    let (whole, decimals) = match amount.split_once('.') {
        Some((w, d)) => (w, Some(d)),
        None => (amount, None),
    };
    let whole = if whole.is_empty() { "0" } else { whole };
    let mut grouped = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(c);
    }
    match decimals {
        Some(d) => format!("{grouped}.{d}"),
        None => grouped,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(start: &str, keys: &str) -> String {
        keys.chars().fold(start.to_owned(), |a, c| {
            let key = match c {
                '.' => Key::Point,
                '<' => Key::Delete,
                d => Key::Digit(d),
            };
            press(&a, key)
        })
    }

    #[test]
    fn digits_append_and_replace_a_lone_zero() {
        assert_eq!(typed("15000", "5"), "150005");
        assert_eq!(typed("0", "7"), "7");
        assert_eq!(typed("", "0"), "0");
        assert_eq!(typed("0", "0"), "0");
    }

    #[test]
    fn one_point_and_at_most_two_decimals() {
        assert_eq!(typed("12", ".5.67"), "12.56");
        assert_eq!(typed("", "."), "0.");
        assert_eq!(typed("0", ".5"), "0.5");
    }

    #[test]
    fn at_most_seven_digits_before_the_point() {
        assert_eq!(typed("", "123456789"), "1234567");
        assert_eq!(typed("1234567", ".89"), "1234567.89");
    }

    #[test]
    fn delete_removes_the_last_character() {
        assert_eq!(typed("15000", "<<"), "150");
        assert_eq!(typed("1.5", "<"), "1.");
        assert_eq!(typed("1", "<<"), "");
    }

    #[test]
    fn shows_thousands_commas() {
        assert_eq!(display("15000"), "15,000");
        assert_eq!(display("1234567.89"), "1,234,567.89");
        assert_eq!(display("123"), "123");
        assert_eq!(display("1000."), "1,000.");
        assert_eq!(display(""), "0");
        assert_eq!(display("0.5"), "0.5");
    }
}
