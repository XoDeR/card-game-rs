use std::collections::VecDeque;

use crate::card::{Suit, Value, Card};
use crate::player::Player;

pub type Cards = Vec<Card>;
pub type Deck = VecDeque<Card>;
pub type Players = Vec<Player>;
pub type Play = Option<Card>;