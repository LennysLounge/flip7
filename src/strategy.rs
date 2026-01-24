use crate::{game::Player, strategy::point_max::PointMax};

mod point_max;

#[derive(Clone)]
pub enum Strategy {
    AlwaysHit,
    PointMax(PointMax),
}

impl Strategy {
    pub fn point_max(point_max: i32) -> Self {
        Self::PointMax(PointMax::new(point_max))
    }
    pub fn name(&self) -> &str {
        match self {
            Strategy::AlwaysHit => "always hit",
            Strategy::PointMax(s) => &s.name,
        }
    }

    pub fn hit_or_stay(&self, player: &Player) -> HitOrStay {
        match self {
            Strategy::AlwaysHit => HitOrStay::Hit,
            Strategy::PointMax(s) => s.hit_or_stay(player),
        }
    }
}

#[derive(Debug)]
pub enum HitOrStay {
    Hit,
    Stay,
}
