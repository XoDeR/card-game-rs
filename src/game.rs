use crate::card::{Suit, Value, Card};
use crate::dealer::{Dealer};
use crate::deck::{DisplayDeck};
use crate::player_cycle::{PlayerCycle};
use crate::player::{Player};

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
    {
        let hands = dealer.draw_hands(n_players, N_INITIAL_CARDS);
        players.take_hands(hands);
    }

    // extract no_move_counter
    let mut no_move_counter = players.no_move_counter;

    println!("Dealer deck {}", DisplayDeck(&dealer.deck));

    dealer.flip_first_card();
    let mut play = Some(dealer.top_card());

    if let Some(card) = play {
        println!("Top card is: {}", card);
    }

    loop {
        if no_move_counter > n_players as u32 {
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

        if play.is_none() {
            // no card played
            if dealer.deck_empty() {
                println!("{} does not have a suitable card and the deck is empty, skipping turn", player.name);
                no_move_counter += 1;
            } else {
                let new_card = dealer.draw(1);
                
                println!("{} does not have a suitable card, taking from deck {}", player.name, &new_card[0]);
                no_move_counter = 0;

                play = player.play_from_cards(&top_card, new_card.clone());

                if play.is_none() {
                    player.take_cards(new_card)
                }
            }
        }

        if let Some(card)= play {
            // card played
            println!("{} plays {}", player.name, card);
            no_move_counter = 0;
            dealer.discard(card);

            if game_over(player) {
                println!("{} won! Game over.", player.name);
                break;
            }
        }

        players.no_move_counter = no_move_counter;
    }
}

fn game_over(player: &Player) -> bool {
    player.hand.is_empty()
}