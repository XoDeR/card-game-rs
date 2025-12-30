use crate::card::{Card};
use crate::types::{Cards, Deck};
use crate::game::{N_CARDS};
use crate::deck::{generate_deck};

#[derive(Debug)]
pub struct Dealer {
    pub deck: Deck,
    pub pile: Cards,
}

impl Dealer {
    pub fn new() -> Self {
        let deck = generate_deck();
        let pile: Cards = Vec::with_capacity(N_CARDS);
        Self { deck, pile }
    }

    pub fn draw(&mut self, n_cards: usize) -> Cards {
        let n_available = self.deck.len();

        // check there are enough cards in deck
        debug_assert!(n_cards <= n_available);
        self.draw_from_deck(n_cards)
    }

    // Draw n_cards from deck
    fn draw_from_deck(&mut self, n_cards: usize) -> Cards {
        let n_available = self.deck.len();
        debug_assert!(
            n_available >= n_cards,
            "n_available: {}, n_cards: {}",
            n_available,
            n_cards
        );
        let start = n_available - n_cards;
        self.deck.drain(start..).collect()
    }

    pub fn draw_hands(&mut self, n_players: usize, n_cards: usize) -> Vec<Cards> {
        let mut hands: Vec<Cards> = Vec::with_capacity(n_players);
        for _ in 0..n_players {
            let hand = self.draw(n_cards);
            hands.push(hand);
        }
        hands
    }

    pub fn discard(&mut self, card: Card) {
        self.pile.push(card);
    }

    pub fn flip_first_card(&mut self) {
        let card = self.draw(1).into_iter().nth(0).expect("no cards drawn");
        self.discard(card);
    }

    pub fn top_card(&self) -> Card {
        *self.pile.last().expect("empty pile")
    }

    pub fn deck_empty(&self) -> bool {
        self.deck.is_empty()
    }
}

