//! Sample data from the handoff. All names, amounts and account numbers
//! are made up.

use nilk::prelude::Color;

use crate::theme::*;

pub const USER_NAME: &str = "Tobi Adeyemi";
pub const USER_INITIALS: &str = "TA";
pub const BALANCE: &str = "₦248,500.00";
/// The account number as shown, and as copied.
pub const ACCOUNT_NUMBER: &str = "204 100 4821";
pub const ACCOUNT_DIGITS: &str = "2041004821";

/// Who Send money pays.
pub struct Recipient {
    pub name: &'static str,
    pub initials: &'static str,
    pub account: &'static str,
}

pub const RECIPIENT: Recipient = Recipient {
    name: "Ada Okafor",
    initials: "AO",
    account: "Account •••• 2290",
};

/// Money in or out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    In,
    Out,
}

/// What an activity row's tile shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    /// An icon from `assets/icons/`.
    Icon(&'static str),
    Initials(&'static str),
}

/// One transaction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transaction {
    /// Its day header on Activity.
    pub day: &'static str,
    pub name: &'static str,
    /// Its meta line on Home, and on Activity.
    pub home_meta: &'static str,
    pub meta: &'static str,
    pub amount: &'static str,
    pub direction: Direction,
    /// Its tile on Home; Activity shows `initials`.
    pub home_tile: Tile,
    pub initials: &'static str,
    pub tile_bg: Color,
    pub tile_fg: Color,
}

pub const TRANSACTIONS: [Transaction; 5] = [
    Transaction {
        day: "TODAY",
        name: "Salary",
        home_meta: "Today · 08:12",
        meta: "Transfer in · 08:12",
        amount: "+₦450,000",
        direction: Direction::In,
        home_tile: Tile::Icon("arrow-down-left"),
        initials: "SA",
        tile_bg: POSITIVE_TINT,
        tile_fg: POSITIVE,
    },
    Transaction {
        day: "YESTERDAY",
        name: "Ada Okafor",
        home_meta: "Transfer · Yesterday",
        meta: "Transfer · 18:40",
        amount: "−₦15,000",
        direction: Direction::Out,
        home_tile: Tile::Initials("AO"),
        initials: "AO",
        tile_bg: ACCENT_TINT,
        tile_fg: ACCENT,
    },
    Transaction {
        day: "13 DEC",
        name: "Groceries",
        home_meta: "Card · 13 Dec",
        meta: "Card · 16:05",
        amount: "−₦12,450",
        direction: Direction::Out,
        home_tile: Tile::Icon("bag"),
        initials: "GR",
        tile_bg: WARM_TINT,
        tile_fg: WARM,
    },
    Transaction {
        day: "13 DEC",
        name: "Electricity",
        home_meta: "Bill · 13 Dec",
        meta: "Bill · 09:30",
        amount: "−₦10,000",
        direction: Direction::Out,
        home_tile: Tile::Icon("receipt"),
        initials: "EL",
        tile_bg: NEUTRAL,
        tile_fg: INK,
    },
    Transaction {
        day: "12 DEC",
        name: "Airtime top-up",
        home_meta: "12 Dec",
        meta: "Bill · 20:14",
        amount: "−₦2,000",
        direction: Direction::Out,
        home_tile: Tile::Icon("phone"),
        initials: "AT",
        tile_bg: NEUTRAL,
        tile_fg: INK,
    },
];

/// Home's Recent list: the handoff shows these four (not Electricity).
pub fn recent() -> impl Iterator<Item = &'static Transaction> {
    TRANSACTIONS.iter().filter(|t| t.name != "Electricity")
}

/// Activity's filter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Filter {
    #[default]
    All,
    MoneyIn,
    MoneyOut,
}

impl Filter {
    pub const ALL: [Filter; 3] = [Filter::All, Filter::MoneyIn, Filter::MoneyOut];

    pub fn label(self) -> &'static str {
        match self {
            Filter::All => "All",
            Filter::MoneyIn => "Money in",
            Filter::MoneyOut => "Money out",
        }
    }

    pub fn shows(self, t: &Transaction) -> bool {
        match self {
            Filter::All => true,
            Filter::MoneyIn => t.direction == Direction::In,
            Filter::MoneyOut => t.direction == Direction::Out,
        }
    }
}

/// One line of the Activity list: a day header or a transaction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Line {
    Day(&'static str),
    Row(&'static Transaction),
}

/// The Activity list under `filter`: each day's header, only above days
/// that have rows.
pub fn activity(filter: Filter) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut last = None;
    for t in TRANSACTIONS.iter().filter(|t| filter.shows(t)) {
        if last != Some(t.day) {
            lines.push(Line::Day(t.day));
            last = Some(t.day);
        }
        lines.push(Line::Row(t));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape(filter: Filter) -> Vec<&'static str> {
        activity(filter)
            .into_iter()
            .map(|l| match l {
                Line::Day(d) => d,
                Line::Row(t) => t.name,
            })
            .collect()
    }

    #[test]
    fn days_show_only_with_rows() {
        assert_eq!(
            shape(Filter::All),
            [
                "TODAY",
                "Salary",
                "YESTERDAY",
                "Ada Okafor",
                "13 DEC",
                "Groceries",
                "Electricity",
                "12 DEC",
                "Airtime top-up"
            ]
        );
        assert_eq!(shape(Filter::MoneyIn), ["TODAY", "Salary"]);
        assert_eq!(
            shape(Filter::MoneyOut),
            [
                "YESTERDAY",
                "Ada Okafor",
                "13 DEC",
                "Groceries",
                "Electricity",
                "12 DEC",
                "Airtime top-up"
            ]
        );
    }

    #[test]
    fn home_shows_four_recent() {
        let names: Vec<_> = recent().map(|t| t.name).collect();
        assert_eq!(
            names,
            ["Salary", "Ada Okafor", "Groceries", "Airtime top-up"]
        );
    }
}
