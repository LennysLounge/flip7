use std::{io::Write, time::Instant};

use crate::{game::Game, statistics::Statistics, strategy::Strategy};

pub mod card;
pub mod game;
pub mod statistics;
pub mod strategy;

fn main() {
    let mut stats = Statistics::default();
    //stats.add_strategy(Strategy::AlwaysHit);
    // stats.add_strategy(Strategy::point_max(27));
    // stats.add_strategy(Strategy::max_bust_chance(0.23));
    // stats.add_strategy(Strategy::expected_value(0.0));
    stats.add_strategy(Strategy::expected_value(-1.0));
    //stats.add_strategy(Strategy::expected_value_with_lookahead(-1.0, 1));
    //stats.add_strategy(Strategy::expected_value_modified(0.0, 9));

    //stats.add_strategy(Strategy::expected_value(0.0));
    

    // let mut game = Game::new(&mut stats);
    // game.enable_log();
    // game.set_seed(2310108808791589445);
    // //game.run_round();
    // game.run_game();
    // //stats.print_stats();

    simulate_games(&mut stats, 1_000_000);

    //find_best2();
}

#[allow(unused)]
fn simulate_games(stats: &mut Statistics, count: i32) {
    let start = Instant::now();

    let width = (count as f32).log10().ceil() as usize;
    for i in 1..=count {
        let game = Game::new(stats);
        game.run_game();
        if i % 1000 == 0 {
            print!("\r{:width$}/{:width$} completed", i, count, width = width);
            std::io::stdout().flush().unwrap();
        }
    }
    println!("");
    println!("");
    println!("time elapsed: {:?}", Instant::now().duration_since(start));
    println!("");

    stats.print_stats();
}

#[allow(unused)]
fn find_best() {
    let start = -10;
    let end = 30;
    let step = 1;
    let mut i = start;
    while i < end {
        let mut stats = Statistics::default();
        stats.add_strategy(Strategy::expected_value_modified(0.0, i));

        for _ in 0..100_000 {
            let game = Game::new(&mut stats);
            game.run_game();
        }
        let avg_round_score =
            stats.players[0].round_scores.iter().sum::<i32>() as f32 / stats.rounds_played as f32;
        println!(
            "correction: {:.2}   avg round score: {}",
            i, avg_round_score
        );
        i += step;
    }
}

#[allow(unused)]
fn find_best2() {
    let start = -3.0;
    let end = 1.0;
    let step = 0.02;
    let mut i = start;
    while i < end {
        let mut stats = Statistics::default();
        stats.add_strategy(Strategy::expected_value_modified(i, 9));

        for _ in 0..100_000 {
            let game = Game::new(&mut stats);
            game.run_game();
        }
        let avg_round_score =
            stats.players[0].round_scores.iter().sum::<i32>() as f32 / stats.rounds_played as f32;
        println!(
            "bias: {:.2}   avg round score: {}",
            i, avg_round_score
        );
        i += step;
    }
}

