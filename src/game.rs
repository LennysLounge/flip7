use std::{fmt::Display, mem};

use rand::{RngCore, SeedableRng, rng, rngs::SmallRng, seq::SliceRandom};

use crate::{card::Card, statistics::Statistics, strategy::HitOrStay};

pub struct Game<'stats> {
    seed: u64,
    rng: SmallRng,
    log: bool,
    print_seed: bool,
    players: Vec<Player>,
    current_player: usize,
    active_players: u8,
    first_player: usize,
    draw_pile: Vec<Card>,
    in_play_pile: Vec<Card>,
    discard_pile: Vec<Card>,
    statistics: &'stats mut Statistics,
}
impl<'stats> Game<'stats> {
    pub fn new(statistics: &'stats mut Statistics) -> Self {
        let seed = rng().next_u64();
        Self {
            seed,
            rng: SmallRng::seed_from_u64(seed),
            log: false,
            print_seed: true,
            players: vec![Player::default(); statistics.player_count()],
            current_player: statistics.player_count(),
            active_players: statistics.player_count() as u8,
            first_player: 0,
            draw_pile: Vec::with_capacity(94),
            in_play_pile: Vec::with_capacity(94),
            discard_pile: Card::FULL_DECK.to_vec(),
            statistics,
        }
    }
    pub fn set_seed(&mut self, seed: u64) {
        self.seed = seed;
        self.rng = SmallRng::seed_from_u64(seed);
    }
    pub fn enable_log(&mut self) {
        self.log = true;
    }
    pub fn run_game(mut self) {
        if self.log {
            println!("Run game");
        }
        while !self.players.iter().any(|p| p.game_points > 200) {
            self.run_round();
        }
        let mut most_points_index = 0;
        let mut most_points = 0;
        for i in 0..self.players.len() {
            if self.players[i].game_points > most_points {
                most_points = self.players[i].game_points;
                most_points_index = i;
            }
        }
        self.statistics.games_played += 1;
        self.statistics.players[most_points_index].wins += 1;
        if self.log {
            println!(
                "Player [{}] '{}' has won",
                most_points_index,
                self.statistics.players[most_points_index].strategy.name()
            );
        }
    }
    pub fn run_round(&mut self) {
        if self.log && self.print_seed {
            println!("Game seed: {}", self.seed);
            self.print_seed = false;
        }
        if self.log {
            println!("Run round");
        }
        while self.active_players > 0 {
            if self.draw_pile.is_empty() {
                mem::swap(&mut self.draw_pile, &mut self.discard_pile);
                self.draw_pile.shuffle(&mut self.rng);
                if self.log {
                    println!(
                        "reshuffle, draw pile: {} on hands: {}",
                        self.draw_pile.len(),
                        self.in_play_pile.len()
                    );
                }
            }
            self.go_to_next_player();
            self.run_turn();
        }
        if self.log {
            println!("Round done");
        }
        for i in 0..self.players.len() {
            let score = self.players[i].get_score();
            if self.players[i].state == PlayerState::Bust {
                self.statistics.players[i].busts += 1;
            }
            if self.players[i].state == PlayerState::Flip7 {
                self.statistics.players[i].flip7s += 1;
            }
            self.statistics.players[i].round_scores.push(score);
            self.players[i].game_points += score;
            self.players[i].bonus_points = 0;
            self.players[i].has_times_two = false;
            self.players[i].has_second_chance = false;
            self.players[i].numbers.clear();
            self.players[i].state = PlayerState::Active;
            if self.log {
                println!(
                    "  Player [{}] '{}' scored {:>3} points, total: {:>3}",
                    i,
                    self.statistics.players[i].strategy.name(),
                    score,
                    self.players[i].game_points
                );
            }
        }
        self.first_player += 1;
        if self.first_player >= self.players.len() {
            self.first_player = 0;
        }
        self.current_player = self.first_player + self.players.len() - 1;
        if self.current_player >= self.players.len() {
            self.current_player = 0;
        }
        if self.log {
            println!(
                "Next round start {}",
                (self.current_player + 1) % self.players.len()
            );
        }
        self.discard_pile.extend(self.in_play_pile.drain(0..));
        self.active_players = self.players.len() as u8;
        self.statistics.rounds_played += 1;
    }
    fn go_to_next_player(&mut self) {
        loop {
            self.current_player += 1;
            if self.current_player >= self.players.len() {
                self.current_player = 0;
            }
            if self.players[self.current_player].state == PlayerState::Active {
                break;
            }
        }
    }
    fn run_turn(&mut self) {
        if self.log {
            println!(
                "\x1b[1mNext player: [{}] {}\x1b[0m",
                self.current_player,
                self.statistics.players[self.current_player].strategy.name()
            );
            self.print_hand(&self.players[self.current_player]);
        }

        let action = self.statistics.players[self.current_player]
            .strategy
            .hit_or_stay(
                self.log,
                &self.players[self.current_player],
                &self.draw_pile,
            );
        if self.log {
            println!("  > {:?}", action);
        }
        match action {
            HitOrStay::Stay => {
                self.players[self.current_player].state = PlayerState::Stay;
                self.active_players -= 1;
            }
            HitOrStay::Hit => {
                let card = self.draw_pile.pop().expect("Draw pile should not be empty");
                if self.log {
                    println!("  drew: {:?}", card);
                }
                match card {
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
                    | Card::Num12 => {
                        if self.players[self.current_player]
                            .numbers
                            .has_number(card.value())
                        {
                            if !self.players[self.current_player].has_second_chance {
                                self.players[self.current_player].state = PlayerState::Bust;
                                self.active_players -= 1;
                                if self.log {
                                    println!("  BUSTED!");
                                }
                            }
                            self.players[self.current_player].has_second_chance = false;
                        } else {
                            self.players[self.current_player].numbers.add(card.value());
                        }
                        if self.players[self.current_player].numbers.count == 7 {
                            self.players[self.current_player].state = PlayerState::Flip7;
                            self.active_players = 0;
                            if self.log {
                                println!("  FLIP 7, round over");
                            }
                        }
                    }
                    Card::Plus2 | Card::Plus4 | Card::Plus6 | Card::Plus8 | Card::Plus10 => {
                        self.players[self.current_player].bonus_points += card.value();
                    }
                    Card::TimesTwo => self.players[self.current_player].has_times_two = true,
                    Card::SecondChange => {
                        self.players[self.current_player].has_second_chance = true
                    }
                    Card::Freeze | Card::FlipThree => (),
                }
                if self.log {
                    self.print_hand(&self.players[self.current_player]);
                }
                self.in_play_pile.push(card);
            }
        }
        self.statistics.turns_played += 1;
    }

    fn print_hand(&self, player: &Player) {
        println!(
            "  hand: {}{}{} = {} {}",
            player.numbers,
            if player.has_times_two { " *2" } else { "" },
            if player.bonus_points > 0 {
                format!(" +{}", player.bonus_points)
            } else {
                "".to_string()
            },
            player.get_score(),
            if player.has_second_chance { " <3" } else { "" },
        );
    }
}

#[derive(Default, Clone)]
pub struct Player {
    pub numbers: NumberSet,
    pub bonus_points: i32,
    pub has_times_two: bool,
    pub has_second_chance: bool,
    pub game_points: i32,
    pub state: PlayerState,
}
impl Player {
    pub fn get_score(&self) -> i32 {
        if self.state == PlayerState::Bust {
            return 0;
        }
        let flip7_bonus = if self.state == PlayerState::Flip7 {
            15
        } else {
            0
        };
        let multiplier = if self.has_times_two { 2 } else { 1 };
        let number_score = self.numbers.score as i32;
        number_score * multiplier + self.bonus_points + flip7_bonus
    }
}
#[derive(Default, Clone, PartialEq, Eq, Debug)]
pub enum PlayerState {
    #[default]
    Active,
    Bust,
    Flip7,
    Stay,
}
#[derive(Default, Clone, Debug)]
pub struct NumberSet {
    bits: u16,
    pub count: u8,
    pub score: u8,
}
impl NumberSet {
    pub fn has_number(&self, num: i32) -> bool {
        self.bits & 1 << num > 0
    }
    pub fn add(&mut self, num: i32) {
        self.bits |= 1 << num;
        self.count += 1;
        self.score += num as u8;
    }
    fn clear(&mut self) {
        self.bits = 0;
        self.count = 0;
        self.score = 0;
    }
}
impl Display for NumberSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[")?;
        let mut first = true;
        for i in 0..=12 {
            if self.bits & 1 << i > 0 {
                if !first {
                    write!(f, ", ")?;
                }
                first = false;
                write!(f, "{}", i)?;
            }
        }
        write!(f, "]")
    }
}
