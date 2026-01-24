use std::{io::Write, time::Instant};

use crate::{game::Game, statistics::Statistics, strategy::Strategy};

pub mod card;
pub mod game;
pub mod statistics;
pub mod strategy;

fn main() {
    let mut stats = Statistics::default();
    //stats.add_strategy(Strategy::AlwaysHit);
    stats.add_strategy(Strategy::max_bust_chance(1.0));

    // let mut game = Game::new(&mut stats);
    // game.enable_log();
    // //game.set_seed(2310108808791589445);
    // //game.run_round();
    // game.run_game();
    // stats.print_stats();

    simulate_games(&mut stats, 1_000_000);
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
