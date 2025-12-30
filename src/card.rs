use strum_macros::EnumIter;
use std::fmt;
use colored::{ColoredString, Colorize};

#[derive(Hash, Eq, Debug, Clone, Copy, EnumIter, PartialEq)]
pub enum Suit {
    S,
    H,
    C,
    D,
    __COUNT,
}

// needed because otherwise we iterate also over sentinel __COUNT
impl Suit {
    pub fn iter() -> impl Iterator<Item = Suit> {
        [Suit::S, Suit::H, Suit::C, Suit::D].into_iter()
    }
}

impl fmt::Display for Suit {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(Hash, Eq, Debug, Clone, Copy, EnumIter, PartialEq)]
pub enum Value {
    N2,
    N3,
    N4,
    N5,
    N6,
    N7,
    N8,
    N9,
    N10,
    J,
    Q,
    K,
    A,
    __COUNT,
}

impl Value {
    pub fn iter() -> impl Iterator<Item = Value> {
        [
            Value::N2,
            Value::N3,
            Value::N4,
            Value::N5,
            Value::N6,
            Value::N7,
            Value::N8,
            Value::N9,
            Value::N10,
            Value::J,
            Value::Q,
            Value::K,
            Value::A,
        ]
        .into_iter()
    }
}


impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(Hash, Copy, Clone, PartialEq, Eq)]
pub struct Card {
    pub suit: Suit,
    pub value: Value,
}

impl Card {
    pub fn is_equal(&self, other: &Card) -> bool {
        self.suit == other.suit && self.value == other.value
    }
}

impl fmt::Debug for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", fmt_card(self))
    }
}

fn fmt_value(value: Value) -> &'static str {
    match value {
        Value::N2  => "2",
        Value::N3  => "3",
        Value::N4  => "4",
        Value::N5  => "5",
        Value::N6  => "6",
        Value::N7  => "7",
        Value::N8  => "8",
        Value::N9  => "9",
        Value::N10 => "10",
        Value::J   => "J",
        Value::Q   => "Q",
        Value::K   => "K",
        Value::A   => "A",
        Value::__COUNT => unreachable!(),
    }
}

fn fmt_suit(suit: Suit) -> ColoredString {
    match suit {
        Suit::S => "♠".black(),      // spades (black)
        Suit::C => "♣".black(),      // clubs (black)
        Suit::H => "♥".red(),        // hearts (red)
        Suit::D => "♦".red(),        // diamonds (red)
        Suit::__COUNT => unreachable!(),
    }
}

pub fn fmt_card(card: &Card) -> ColoredString {
    let v = fmt_value(card.value);
    let s = fmt_suit(card.suit);

    format!("{}{}", v, s).into()
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}