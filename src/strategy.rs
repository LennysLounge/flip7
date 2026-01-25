use crate::{
    card::Card,
    game::Player,
    strategy::{
        expected_value::ExpectedValue, expected_value_mod::EVMod,
        expected_value_with_lookahead::EVWithLookahead, max_bust_chance::MaxBustChance,
        point_max::PointMax,
    },
};

mod expected_value;
mod expected_value_mod;
mod expected_value_with_lookahead;
mod max_bust_chance;
mod point_max;

#[derive(Clone)]
pub enum Strategy {
    AlwaysHit,
    PointMax(PointMax),
    MaxBustChance(MaxBustChance),
    EV(ExpectedValue),
    EVWithLookahead(EVWithLookahead),
    EVMod(EVMod),
}

impl Strategy {
    pub fn point_max(point_max: i32) -> Self {
        Self::PointMax(PointMax::new(point_max))
    }
    pub fn max_bust_chance(max_bust_chance: f32) -> Self {
        Self::MaxBustChance(MaxBustChance::new(max_bust_chance))
    }
    pub fn expected_value(bias: f32) -> Self {
        Self::EV(ExpectedValue::new(bias))
    }
    pub fn expected_value_modified(bias: f32, correction: i32) -> Self {
        Self::EVMod(EVMod::new(bias, correction))
    }
    pub fn expected_value_with_lookahead(bias: f32, depth: i32) -> Self {
        Self::EVWithLookahead(EVWithLookahead::new(bias, depth))
    }
    pub fn name(&self) -> &str {
        match self {
            Strategy::AlwaysHit => "always hit",
            Strategy::PointMax(s) => &s.name,
            Strategy::MaxBustChance(s) => &s.name,
            Strategy::EV(s) => &s.name,
            Strategy::EVWithLookahead(s) => &s.name,
            Strategy::EVMod(s) => &s.name,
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
            Strategy::EV(s) => s.hit_or_stay(log, player, draw_pile),
            Strategy::EVWithLookahead(s) => s.hit_or_stay(log, player, draw_pile),
            Strategy::EVMod(s) => s.hit_or_stay(log, player, draw_pile),
        }
    }
}

#[derive(Debug)]
pub enum HitOrStay {
    Hit,
    Stay,
}
