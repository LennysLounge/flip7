use crate::{game::Game, statistics::Statistics, strategy::Strategy};

pub mod card;
pub mod game;
pub mod statistics;
pub mod strategy;

fn main() {
    let mut stats = Statistics::default();
    stats.add_strategy(Strategy::AlwaysHit);
    stats.add_strategy(Strategy::AlwaysHit);

    let mut game = Game::new(&mut stats);
    game.enable_log();
    game.set_seed(2310108808791589445);
    //game.run_round();
    game.run_game();
    stats.print_stats();
}
