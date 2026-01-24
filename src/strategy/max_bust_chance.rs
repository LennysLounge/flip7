use crate::{card::Card, game::Player, strategy::HitOrStay};

#[derive(Clone)]
pub struct MaxBustChance {
    max_bust_chance: f32,
    pub name: String,
}
impl MaxBustChance {
    pub fn new(max_bust_chance: f32) -> Self {
        Self {
            max_bust_chance,
            name: format!("max {:.2} % bust chance", max_bust_chance * 100.0),
        }
    }
    pub fn hit_or_stay(&self, log: bool, player: &Player, draw_pile: &Vec<Card>) -> HitOrStay {
        let cards_total = draw_pile.len();
        let cards_that_would_bust = draw_pile
            .iter()
            .filter(|c| c.is_number_card())
            .filter(|c| player.numbers.has_number(c.value()))
            .count();
        let bust_chance = cards_that_would_bust as f32 / cards_total as f32;
        if log {
            println!(
                "  cards: {}, cards that would bust: {}, bust chance: {:.2} %",
                cards_total, cards_that_would_bust, bust_chance * 100.0
            );
        }
        if bust_chance > self.max_bust_chance {
            HitOrStay::Stay
        } else {
            HitOrStay::Hit
        }
    }
}
