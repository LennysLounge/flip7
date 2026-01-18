#![allow(unused)]

mod game;
mod strategy;

use std::io::Write;

use rand::{rng, seq::SliceRandom};

use crate::{
    game::Game,
    strategy::{
        ObviousStrategy, Strategy,
        always_hit::AlwaysHit,
        max_cards::MaxCards,
        max_points::{MaxPoints, MaxPointsNoBonus},
        propability::Propability,
    },
};

fn main() {
    let mut statistics = Statistics::default();
    //statistics.add_strategy(AlwaysHit);
    statistics.add_strategy(Propability::hit_when_bust_propability_lower_than(0.2));
    //statistics.add_strategy(MaxPoints::new(20));

    // let mut game = Game::new(&mut statistics);
    // game.enable_log();
    // game.set_seed(15900157902811241278);
    // game.start();
    // game.play_round();

    for i in 0..100_000 {
        let mut game = Game::new(&mut statistics);
        game.enable_log();
        game.play_game();
        if i % 1000 == 0 {
            print!("\r{:6}/{:6} completed", i, 100_000);
            std::io::stdout().flush().unwrap();
        }
    }
    println!("");

    let rounds_played = statistics.rounds_played;
    let games_played = statistics.games_played;
    println!("rounds played: {rounds_played}");
    for player in statistics.players.iter() {
        println!(
            "Player {:<30}\nwins: {:>6}/{} \t{:>4.1} \tbust percent: {:>4.1}% \tflip 7 percent: {:>4.1}% \taverage score: {:>3.1} \taverage score without busts: {:>3.1}",
            format!("<{}>", player.strategy.name()),
            player.wins,
            games_played,
            (player.wins as f32 / games_played as f32) * 100.0,
            (player.busts as f32 / rounds_played as f32) * 100.0,
            (player.flip7s as f32 / rounds_played as f32) * 100.0,
            player.round_scores.iter().sum::<i32>() as f32 / rounds_played as f32,
            player.round_scores.iter().sum::<i32>() as f32 / (rounds_played - player.busts) as f32
        );
    }
}

struct PlayerAggregation {
    strategy: Box<dyn Strategy>,
    wins: i32,
    busts: i32,
    flip7s: i32,
    round_scores: Vec<i32>,
}
impl PlayerAggregation {
    fn new(strat: impl Strategy + 'static) -> Self {
        Self {
            strategy: Box::new(strat),
            wins: 0,
            busts: 0,
            flip7s: 0,
            round_scores: Vec::new(),
        }
    }
}

#[derive(Default)]
struct Statistics {
    games_played: i32,
    rounds_played: i32,
    players: Vec<PlayerData>,
}
impl Statistics {
    fn add_strategy(&mut self, strat: impl Strategy + Clone + 'static) -> usize {
        let id = self.players.len();
        self.players.push(PlayerData {
            id,
            strategy: Box::new(ObviousStrategy::new(strat)),
            wins: 0,
            busts: 0,
            flip7s: 0,
            round_scores: Vec::new(),
        });
        id
    }
}
struct PlayerData {
    id: usize,
    strategy: Box<dyn Strategy>,
    wins: i32,
    busts: i32,
    flip7s: i32,
    round_scores: Vec<i32>,
}
