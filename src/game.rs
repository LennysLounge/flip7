use std::{marker::PhantomData, ops::Index};

use rand::{RngCore, SeedableRng, rng, rngs::SmallRng, seq::SliceRandom};

use crate::{
    Statistics,
    strategy::{HitOrStay, Strategy},
};

pub struct Game<'a> {
    statistics: &'a mut Statistics,
    seed: u64,
    rng: SmallRng,
    players: Vec<Player>,
    draw_pile: Vec<Card>,
    discard_pile: Vec<Card>,
    log: bool,
    game_over: bool,
}
impl<'a> Game<'a> {
    pub fn new(statistics: &'a mut Statistics) -> Self {
        let mut deck = full_deck();
        let seed = rng().next_u64();
        let rng = SmallRng::seed_from_u64(seed);
        let mut players = Vec::new();
        for player_data in statistics.players.iter() {
            players.push(Player {
                id: player_data.id,
                strategy: player_data.strategy.clone_box(),
                points: 0,
                hand: Vec::new(),
                status: PlayerStatus::Active,
            })
        }
        Self {
            seed,
            rng,
            statistics,
            players,
            draw_pile: Vec::new(),
            discard_pile: deck,
            log: false,
            game_over: false,
        }
    }

    pub fn set_seed(&mut self, seed: u64) {
        self.seed = seed;
        self.rng = SmallRng::seed_from_u64(seed);
    }

    pub fn enable_log(&mut self) {
        self.log = true;
    }

    pub fn start(&mut self) {
        if self.game_over {
            return;
        }
        if self.log {
            println!("Game seed: {}", self.seed);
        }
        for player in self.players.iter_mut() {
            player.points = 0;
            player.strategy.set_log_enabled(self.log);
        }
    }

    pub fn play_round(&mut self) {
        if self.game_over {
            return;
        }
        self.play_round_internal();
        self.statistics.rounds_played += 1;

        let mut players_who_have_won = self
            .players
            .iter()
            .filter(|p| p.points > 200)
            .collect::<Vec<_>>();
        players_who_have_won.sort_by_key(|p| -p.points);
        let winner = players_who_have_won.first();
        if let Some(winner) = winner {
            self.statistics.players[winner.id].wins += 1;
            if self.log {
                println!("Player {} has won with {} points", winner.id, winner.points);
            }
            self.game_over();
        }
    }

    fn game_over(&mut self) {
        self.statistics.games_played += 1;
        self.game_over = true;
    }

    pub fn play_game(mut self) {
        if self.game_over {
            return;
        }
        self.start();
        loop {
            self.play_round();
            if self.game_over {
                break;
            } else {
                if self.log {
                    println!("No winner yet, new round");
                }
            }
        }
    }

    fn play_round_internal(&mut self) {
        for player in self.players.iter() {
            if player.status != PlayerStatus::Active {
                panic!("Player is not active at the beginning of the round. This is a bug");
            }
            if !player.hand.is_empty() {
                panic!("Player hand is not empty at the beginning of the round. This is a bug");
            }
        }

        let mut one_player_active = true;
        let mut ended_with_flip7 = false;
        'round: while !ended_with_flip7 && one_player_active {
            one_player_active = false;
            for id in 0..self.players.len() {
                if self.draw_pile.is_empty() {
                    if self.log {
                        println!("---- shuffle cards ----");
                    }
                    self.draw_pile.extend(self.discard_pile.drain(0..));
                    self.draw_pile.shuffle(&mut self.rng);
                    self.players.iter_mut().for_each(|p| p.strategy.reshuffle());
                }
                if self.players[id].status != PlayerStatus::Active {
                    continue;
                }
                one_player_active = true;
                if self.log {
                    println!("Player {id} current hand: {:?}", self.players[id].hand);
                }
                let action = self.players[id]
                    .strategy
                    .as_ref()
                    .hit_or_stay(&self.players[id].hand);
                if self.log {
                    println!("Player {id} chose {action:?}");
                }
                match action {
                    HitOrStay::Hit => {
                        let card = self
                            .draw_pile
                            .pop()
                            .expect("The draw pile should always be full");
                        if self.log {
                            println!("Player {id} flipped a {card:?}");
                        }
                        self.players
                            .iter_mut()
                            .for_each(|p| p.strategy.card_drawn(card.clone()));
                        let player_busted = self.players[id]
                            .hand
                            .iter()
                            .any(|c| c.is_number_card() && c == &card);
                        if player_busted {
                            let player_has_second_chance = self.players[id]
                                .hand
                                .iter()
                                .position(|c| c == &Card::SecondChange);
                            if let Some(second_chance_position) = player_has_second_chance {
                                if self.log {
                                    println!("Player {id} used second chance");
                                }
                                self.discard_pile.push(card.clone());
                                self.players
                                    .iter_mut()
                                    .for_each(|p| p.strategy.card_discarded(card.clone()));
                                let second_chance =
                                    self.players[id].hand.remove(second_chance_position);
                                self.discard_pile.push(second_chance.clone());
                                self.players
                                    .iter_mut()
                                    .for_each(|p| p.strategy.card_discarded(second_chance.clone()));
                            } else {
                                if self.log {
                                    println!("Player {id} busted");
                                }
                                self.discard_pile.push(card.clone());
                                self.players
                                    .iter_mut()
                                    .for_each(|p| p.strategy.card_discarded(card.clone()));
                                self.statistics.players[id].busts += 1;
                                self.players[id].status = PlayerStatus::Busted;
                            }
                        } else {
                            self.players[id].hand.push(card.clone());
                            let flip7 = self.players[id]
                                .hand
                                .iter()
                                .filter(|c| c.is_number_card())
                                .count()
                                == 7;
                            if flip7 {
                                self.statistics.players[id].flip7s += 1;
                                if self.log {
                                    println!("Player {id} flipped 7");
                                }
                                self.players[id].status = PlayerStatus::Flip7;
                                break 'round;
                            }
                        }
                    }
                    HitOrStay::Stay => {
                        self.players[id].status = PlayerStatus::Stayed;
                    }
                }
            }
        }
        if self.log {
            if ended_with_flip7 {
                println!("Round over, there was a flip 7");
            } else if !one_player_active {
                println!("Round over, all players are done playing");
            }
            println!("Points scored:");
        }
        for player in self.players.iter_mut() {
            let score = {
                if player.status == PlayerStatus::Busted {
                    0
                } else {
                    let mut score: i32 = player.hand.iter().map(|c| c.value()).sum();
                    let has_times_two = player.hand.iter().any(|c| c == &Card::TimesTwo);
                    if has_times_two {
                        score = score * 2;
                    }
                    if player.status == PlayerStatus::Flip7 {
                        score = score + 15;
                    }
                    score
                }
            };
            if self.log {
                if player.status == PlayerStatus::Busted {
                    println!("    Player {} busted: 0 points", player.id);
                } else if player.status == PlayerStatus::Flip7 {
                    println!(
                        "    Player {} flipped 7 and scored: {} points",
                        player.id, score
                    );
                } else {
                    println!("    Player {} scored: {} points", player.id, score);
                }
            }
            player.points += score;
            self.statistics.players[player.id].round_scores.push(score);
        }
        if self.log {
            println!("Total scores:");
            for player in self.players.iter() {
                println!(
                    "    Player {}, {} points <{}>",
                    player.id,
                    player.points,
                    player.strategy.name()
                );
            }
        }
        // reset
        for id in 0..self.players.len() {
            self.players[id].status = PlayerStatus::Active;
            let cards_in_hand = self.players[id].hand.drain(0..).collect::<Vec<_>>();
            for card in cards_in_hand {
                self.players
                    .iter_mut()
                    .for_each(|p| p.strategy.card_discarded(card.clone()));
            }
            self.discard_pile.extend(self.players[id].hand.drain(0..));
        }
    }
}

pub enum GameState<'a> {
    GameOver(Game<'a>),
    Running(Game<'a>),
}

struct Player {
    id: usize,
    strategy: Box<dyn Strategy>,
    points: i32,
    hand: Vec<Card>,
    status: PlayerStatus,
}

#[derive(Debug, PartialEq, Eq)]
enum PlayerStatus {
    Active,
    Stayed,
    Busted,
    Flip7,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Card {
    Num0,
    Num1,
    Num2,
    Num3,
    Num4,
    Num5,
    Num6,
    Num7,
    Num8,
    Num9,
    Num10,
    Num11,
    Num12,
    Plus2,
    Plus4,
    Plus6,
    Plus8,
    Plus10,
    TimesTwo,
    Freeze,
    FlipThree,
    SecondChange,
}

impl Card {
    pub fn is_number_card(&self) -> bool {
        match self {
            Card::Num0
            | Card::Num1
            | Card::Num2
            | Card::Num3
            | Card::Num4
            | Card::Num5
            | Card::Num6
            | Card::Num7
            | Card::Num8
            | Card::Num9
            | Card::Num10
            | Card::Num11
            | Card::Num12 => true,
            Card::Plus2
            | Card::Plus4
            | Card::Plus6
            | Card::Plus8
            | Card::Plus10
            | Card::TimesTwo
            | Card::Freeze
            | Card::FlipThree
            | Card::SecondChange => false,
        }
    }
    pub fn value(&self) -> i32 {
        match self {
            Card::Num0 => 0,
            Card::Num1 => 1,
            Card::Num2 => 2,
            Card::Num3 => 3,
            Card::Num4 => 4,
            Card::Num5 => 5,
            Card::Num6 => 6,
            Card::Num7 => 7,
            Card::Num8 => 8,
            Card::Num9 => 9,
            Card::Num10 => 10,
            Card::Num11 => 11,
            Card::Num12 => 12,
            Card::Plus2 => 2,
            Card::Plus4 => 4,
            Card::Plus6 => 6,
            Card::Plus8 => 8,
            Card::Plus10 => 10,
            Card::TimesTwo => 0,
            Card::Freeze => 0,
            Card::FlipThree => 0,
            Card::SecondChange => 0,
        }
    }
}

#[rustfmt::skip]
pub fn full_deck() -> Vec<Card>{
    use Card::*;
    vec![
        Num0,
        Num1,
        Num2, Num2,
        Num3, Num3, Num3,
        Num4, Num4, Num4, Num4, 
        Num5, Num5, Num5, Num5, Num5, 
        Num6, Num6, Num6, Num6, Num6, Num6, 
        Num7, Num7, Num7, Num7, Num7, Num7, Num7, 
        Num8, Num8, Num8, Num8, Num8, Num8, Num8, Num8, 
        Num9, Num9, Num9, Num9, Num9, Num9, Num9, Num9, Num9, 
        Num10, Num10, Num10, Num10, Num10, Num10, Num10, Num10, Num10, Num10, 
        Num11, Num11, Num11, Num11, Num11, Num11, Num11, Num11, Num11, Num11, Num11, 
        Num12, Num12, Num12, Num12, Num12, Num12, Num12, Num12, Num12, Num12, Num12, Num12, 
        Plus2, Plus4, Plus6, Plus8, Plus10, TimesTwo,
        Freeze, Freeze, Freeze, 
        FlipThree, FlipThree, FlipThree, 
        SecondChange, SecondChange, SecondChange
    ]
}
