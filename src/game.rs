use crate::card::{Suit, Value, Card};
use crate::dealer::{Dealer};
use crate::deck::{DisplayDeck};
use crate::player_cycle::{PlayerCycle};

pub const N_SUITS: usize = Suit::__COUNT as usize;
pub const N_VALUES: usize = Value::__COUNT as usize;
pub const N_CARDS: usize = N_SUITS * N_VALUES;

const N_INITIAL_CARDS: usize = 7; // number of cards in initial player hands

pub fn run() {
    // player cycle
    let n_players = 4;
    let mut players = PlayerCycle::new(n_players);
    println!("Starting game with {}", players.get_names().join(", "));

    // dealer and players' hands
    let mut dealer = Dealer::new();
    let hands = dealer.draw_hands(n_players, N_INITIAL_CARDS);
    players.take_hands(hands);

    println!("Dealer deck {}", DisplayDeck(&dealer.deck));

    dealer.flip_first_card();
    let mut play = Some(dealer.top_card());

    loop {
        if play.is_none() {
            println!("Game is finished in draw");
            break;
        }

        if players.cycle.turn() >= 120 {
            println!("Game is finished in draw. Max turns played");
            break;
        }

        let player = players.next();

        let top_card = dealer.top_card();
        play = player.play_from_hand(&top_card);
    }
}