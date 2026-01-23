use crate::strategy::Strategy;

#[derive(Default)]
pub struct Statistics {
    pub games_played: i32,
    pub rounds_played: i32,
    pub turns_played: i32,
    pub players: Vec<PlayerStatistics>,
}
impl Statistics {
    pub fn add_strategy(&mut self, strategy: Strategy) -> usize {
        let id = self.players.len();
        self.players.push(PlayerStatistics {
            strategy,
            wins: 0,
            busts: 0,
            flip7s: 0,
            round_scores: Vec::new(),
        });
        id
    }
    #[rustfmt::skip]
    pub fn print_stats(&self) {
        {
            let width = (self.games_played.max(self.rounds_played).max(self.turns_played) as f64).log10().ceil() as usize;
            println!("Games played:  {:1$}", self.games_played, width);
            println!("Rounds played: {:1$}", self.rounds_played, width);
            println!("turns played:  {:1$}", self.turns_played, width);
        }
        for (index, player) in self.players.iter().enumerate() {
            let win_percentage = player.wins as f32 / self.games_played as f32 * 100.0;
            let bust_percentage = player.busts as f32 / self.rounds_played as f32 * 100.0;
            let flip7_percentage = player.flip7s as f32 / self.rounds_played as f32 * 100.0;
            let avg_round_score =
                player.round_scores.iter().sum::<i32>() as f32 / self.rounds_played as f32;
            let avg_round_score_no_busts = player.round_scores.iter().sum::<i32>() as f32
                / (self.rounds_played - player.busts) as f32;

            println!("");
            println!("\x1b[1mPlayer [{}] '{}'\x1b[0m", index, player.strategy.name());
            println!("\twins                     {:>10}", player.wins);
            println!("\twin %                    {:>10.2} %", win_percentage);
            println!("\tbusts                    {:>10}", player.busts);
            println!("\tbust %                   {:>10.2} %", bust_percentage);
            println!("\tflip7                    {:>10}", player.flip7s);
            println!("\tflip7 %                  {:>10.2} %", flip7_percentage);
            println!("\tavg round score          {:>10.2}", avg_round_score);
            println!("\tavg round score no busts {:>10.2}",avg_round_score_no_busts);
        }
    }
    pub fn player_count(&self) -> usize {
        self.players.len()
    }
}
pub struct PlayerStatistics {
    pub strategy: Strategy,
    pub wins: i32,
    pub busts: i32,
    pub flip7s: i32,
    pub round_scores: Vec<i32>,
}
