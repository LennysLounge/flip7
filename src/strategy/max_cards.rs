use crate::{
    game::Card,
    strategy::{HitOrStay, Strategy},
};

#[derive(Clone)]
pub struct MaxCards {
    name: String,
    threshold: i32,
}
impl MaxCards {
    pub fn new(threshold: i32) -> Self {
        Self {
            name: format!("maximum {threshold} cards"),
            threshold,
        }
    }
}

impl Strategy for MaxCards {
    fn name<'a>(&'a self) -> &'a str {
        &self.name
    }

    fn hit_or_stay(&self, hand: &Vec<Card>) -> HitOrStay {
        let card_count = hand.iter().filter(|c| c.is_number_card()).count() as i32;
        if card_count < self.threshold {
            HitOrStay::Hit
        } else {
            HitOrStay::Stay
        }
    }

    fn clone_box(&self) -> Box<dyn Strategy> {
        Box::new(self.clone())
    }

    fn card_drawn(&mut self, card: Card) {}

    fn card_discarded(&mut self, card: Card) {}

    fn reshuffle(&mut self) {}
}
