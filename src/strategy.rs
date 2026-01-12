use crate::game::Card;

pub mod always_hit;
pub mod max_cards;
pub mod max_points;

pub trait Strategy {
    fn name<'a>(&'a self) -> &'a str;
    fn hit_or_stay(&self, hand: &Vec<Card>) -> HitOrStay;
    fn clone_box(&self) -> Box<dyn Strategy>;
}

#[derive(Debug)]
pub enum HitOrStay {
    Hit,
    Stay,
}

impl Clone for Box<dyn Strategy> {
    fn clone(&self) -> Self {
        self.clone_box()
    }
}
