use crate::card::{Card};
use crate::types::{Cards, Play};

use rand::seq::SliceRandom;

pub struct Player {
    pub name: &'static str,
    pub hand: Cards,
    strategy: Box<dyn Strategy>,
}

impl Player {
    pub fn new(name: &'static str) -> Self {
        let strategy = RandomStrategy {};
        let hand: Cards = vec![]; // start with empty hand
        Self {
            name,
            hand,
            strategy: Box::new(strategy),
        }
    }

    // Take cards into hand
    pub fn take_cards(&mut self, cards: Cards) {
        debug_assert!(!cards.is_empty());
        self.hand.extend(cards);
    }

    pub fn play_from_cards(&self, top_card: &Card, cards: Cards) -> Play {
        debug_assert!(!cards.is_empty());
        let legal_cards = filter_legal_cards(cards, *top_card);
        match legal_cards.is_empty() {
            true => None,
            false => self.strategy.select_card(legal_cards),
        }
    }

    pub fn play_from_hand(&mut self, top_card: &Card) -> Play {
        let cards = self.hand.clone();
        let card = self.play_from_cards(top_card, cards);

        // remove card from hand
        if let Some(card) = card {
            let index = self
                .hand
                .iter()
                .position(|x| x.is_equal(&card))
                .expect("selected card not in hand");
            self.hand.remove(index);
        }

        // one card left
        if card.is_some() && self.hand.len() == 1 {
            println!("{} has 1 card remaining!", self.name);
        }

        card
    }
}

fn filter_legal_cards(cards: Cards, top_card: Card) -> Cards {
    debug_assert!(!cards.is_empty());

    let n = cards.len();
    let mut legal_cards = Vec::with_capacity(n);

    for card in cards {
        let suit_match = card.suit == top_card.suit;
        let value_match = card.value == top_card.value;
        if suit_match || value_match {
            legal_cards.push(card);
        }
    }
    legal_cards
}

trait Strategy {
    fn select_card(&self, legal_cards: Cards) -> Play;
}

#[derive(Debug)]
struct RandomStrategy {}

impl Strategy for RandomStrategy {
    fn select_card(&self, legal_cards: Cards) -> Play {
        debug_assert!(!legal_cards.is_empty());
        let mut rng = rand::thread_rng();
        let card = *legal_cards.choose(&mut rng).expect("empty legal cards");
        Some(card)
    }
}

