use crate::{
    game::Card,
    strategy::{HitOrStay, Strategy},
};

#[derive(Clone)]
pub struct MaxPoints {
    name: String,
    threshold: i32,
}
impl MaxPoints {
    pub fn new(threshold: i32) -> Self {
        Self {
            name: format!("maximum {threshold} points"),
            threshold,
        }
    }
}

impl Strategy for MaxPoints {
    fn name<'a>(&'a self) -> &'a str {
        &self.name
    }

    fn hit_or_stay(&self, hand: &Vec<Card>) -> HitOrStay {
        let current_score: i32 = hand.iter().map(|c| c.value()).sum();
        if current_score < self.threshold {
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

#[derive(Clone)]
pub struct MaxPointsNoBonus {
    name: String,
    threshold: i32,
}
impl MaxPointsNoBonus {
    pub fn new(threshold: i32) -> Self {
        Self {
            name: format!("maximum {threshold} points no bonus"),
            threshold,
        }
    }
}

impl Strategy for MaxPointsNoBonus {
    fn name<'a>(&'a self) -> &'a str {
        &self.name
    }

    fn hit_or_stay(&self, hand: &Vec<Card>) -> HitOrStay {
        let current_score: i32 = hand
            .iter()
            .filter(|c| c.is_number_card())
            .map(|c| c.value())
            .sum();
        if current_score < self.threshold {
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
