use crate::{game::Player, strategy::HitOrStay};

#[derive(Clone)]
pub struct PointMax {
    max_points: i32,
    pub name: String,
}
impl PointMax {
    pub fn new(max_points: i32) -> Self {
        Self {
            max_points,
            name: format!("max {} points", max_points),
        }
    }
    pub fn hit_or_stay(&self, player: &Player) -> HitOrStay {
        if player.get_score() >= self.max_points {
            HitOrStay::Stay
        } else {
            HitOrStay::Hit
        }
    }
}
