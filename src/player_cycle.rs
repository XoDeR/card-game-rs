use crate::types::{Players, Cards};
use crate::cycle::Cycle;
use crate::player::Player;
use crate::deck::DisplayHand;

pub struct PlayerCycle {
    players: Players,
    pub cycle: Cycle,
    pub no_move_counter: u32,
}

impl PlayerCycle {
    pub fn new(n_players: usize) -> Self {
        let players = generate_players(n_players);
        let cycle = Cycle::new(n_players);
        Self { players, cycle, no_move_counter: 0, }
    }

    pub fn next(&mut self) -> &mut Player {
        let index = self.cycle.next().expect("no cycle values");
        let player = self.players.get_mut(index).expect("no players");
        //println!("Turn: {} | Player: {}", self.cycle.turn(), player.name,);
        player
    }

    pub fn get_names(&self) -> Vec<&str> {
        self.players.iter().map(|x| x.name).collect()
    }

    // Take hands, one for each player
    pub fn take_hands(&mut self, hands: Vec<Cards>) {
        assert_eq!(self.players.len(), hands.len());
        for (player, hand) in self.players.iter_mut().zip(hands.into_iter()) {
            let hand_for_print = hand.clone();
            
            player.take_cards(hand);
            
            println!("{}  has been dealt: {}", player.name, DisplayHand(&hand_for_print));
        }
    }
}

fn generate_players(n_players: usize) -> Players {
    let names = ["Alice", "Bob", "Carol", "Eve"];
    let mut players: Players = Vec::with_capacity(n_players);
    for name in names.iter() {
        let player = Player::new(name);
        players.push(player);
    }
    players
}