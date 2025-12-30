use crate::types::{Deck, Cards};
use crate::game::N_CARDS;
use crate::card::{Suit, Value, Card, fmt_card};

use std::fmt;
use strum::IntoEnumIterator;
use rand::seq::SliceRandom;

use std::collections::VecDeque;

pub fn generate_deck() -> Deck {
    let mut cards: Cards = Vec::with_capacity(N_CARDS);

    for suit in Suit::iter() {
        for value in Value::iter() {
            let card = Card {
                suit: suit,
                value: value,
            };
            cards.push(card);
        }
    }

    cards = randomly_shuffle_cards(cards);

    VecDeque::from(cards)   
}

fn randomly_shuffle_cards(mut cards: Cards) -> Cards {
    let mut rng = rand::thread_rng();
    cards.shuffle(&mut rng);
    cards
}

// Wrapper to be able to display the whole deck
pub struct DisplayDeck<'a>(pub &'a Deck);

impl<'a> fmt::Display for DisplayDeck<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for card in self.0 {
            write!(f, "{} ", fmt_card(card))?;
        }
        Ok(())
    }
}

pub struct DisplayHand<'a>(pub &'a Vec<Card>);

impl<'a> fmt::Display for DisplayHand<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for card in self.0 {
            write!(f, "{} ", fmt_card(card))?;
        }
        Ok(())
    }
}

