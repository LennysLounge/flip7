use crate::{
    card::Card,
    game::Player,
    strategy::{
        expected_value::ExpectedValue, max_bust_chance::MaxBustChance, point_max::PointMax,
    },
};

mod expected_value;
mod max_bust_chance;
mod point_max;

#[derive(Clone)]
pub enum Strategy {
    AlwaysHit,
    PointMax(PointMax),
    MaxBustChance(MaxBustChance),
    ExpectedValue(ExpectedValue),
}

impl Strategy {
    pub fn point_max(point_max: i32) -> Self {
        Self::PointMax(PointMax::new(point_max))
    }
    pub fn max_bust_chance(max_bust_chance: f32) -> Self {
        Self::MaxBustChance(MaxBustChance::new(max_bust_chance))
    }
    pub fn expected_value(bias: f32) -> Self {
        Self::ExpectedValue(ExpectedValue::new(bias))
    }
    pub fn name(&self) -> &str {
        match self {
            Strategy::AlwaysHit => "always hit",
            Strategy::PointMax(s) => &s.name,
            Strategy::MaxBustChance(s) => &s.name,
            Strategy::ExpectedValue(s) => &s.name,
        }
    }

    pub fn hit_or_stay(&self, log: bool, player: &Player, draw_pile: &Vec<Card>) -> HitOrStay {
        if player.has_second_chance {
            return HitOrStay::Hit;
        }
        let mut effective_count = player.numbers.count;
        if player.numbers.has_number(0) {
            effective_count -= 1;
        }
        if player.numbers.has_number(1) {
            effective_count -= 1;
        }
        if effective_count < 1 {
            return HitOrStay::Hit;
        }

        match self {
            Strategy::AlwaysHit => HitOrStay::Hit,
            Strategy::PointMax(s) => s.hit_or_stay(player),
            Strategy::MaxBustChance(s) => s.hit_or_stay(log, player, draw_pile),
            Strategy::ExpectedValue(s) => s.hit_or_stay(log, player, draw_pile),
        }
    }
}

#[derive(Debug)]
pub enum HitOrStay {
    Hit,
    Stay,
}
