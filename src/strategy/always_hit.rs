use crate::{
    game::Card,
    strategy::{HitOrStay, Strategy},
};

#[derive(Clone)]
pub struct AlwaysHit;
impl Strategy for AlwaysHit {
    fn name(&self) -> &'static str {
        "always hit"
    }
    fn hit_or_stay(&self, hand: &Vec<Card>) -> HitOrStay {
        HitOrStay::Hit
    }

    fn clone_box(&self) -> Box<dyn Strategy> {
        Box::new(self.clone())
    }

    fn card_drawn(&mut self, card: Card) {}

    fn card_discarded(&mut self, card: Card) {}

    fn reshuffle(&mut self) {}
}
