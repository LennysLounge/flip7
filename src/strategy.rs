use crate::game::Card;

pub mod always_hit;
pub mod max_cards;
pub mod max_points;
pub mod propability;

pub trait Strategy {
    fn set_log_enabled(&mut self, log_enabled: bool) {}
    fn name<'a>(&'a self) -> &'a str;
    fn hit_or_stay(&self, hand: &Vec<Card>) -> HitOrStay;
    fn card_drawn(&mut self, card: Card);
    fn card_discarded(&mut self, card: Card);
    fn reshuffle(&mut self);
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

#[derive(Clone)]
pub struct ObviousStrategy<Strat> {
    inner: Strat,
}
impl<T> ObviousStrategy<T> {
    pub fn new(strat: T) -> Self {
        Self { inner: strat }
    }
}
impl<Strat> Strategy for ObviousStrategy<Strat>
where
    Strat: Strategy + Clone + 'static,
{
    fn name<'a>(&'a self) -> &'a str {
        self.inner.name()
    }

    fn hit_or_stay(&self, hand: &Vec<Card>) -> HitOrStay {
        let has_second_chance = hand.iter().any(|c| c == &Card::SecondChange);
        if has_second_chance {
            return HitOrStay::Hit;
        }
        let has_card_that_can_bust = hand.iter().any(|c| {
            c == &Card::Num2
                || c == &Card::Num3
                || c == &Card::Num4
                || c == &Card::Num5
                || c == &Card::Num6
                || c == &Card::Num7
                || c == &Card::Num8
                || c == &Card::Num9
                || c == &Card::Num10
                || c == &Card::Num11
                || c == &Card::Num12
        });
        if !has_card_that_can_bust {
            return HitOrStay::Hit;
        }

        self.inner.hit_or_stay(hand)
    }

    fn clone_box(&self) -> Box<dyn Strategy> {
        Box::new(self.clone())
    }

    fn card_drawn(&mut self, card: Card) {
        self.inner.card_drawn(card);
    }

    fn card_discarded(&mut self, card: Card) {
        self.inner.card_discarded(card);
    }

    fn reshuffle(&mut self) {
        self.inner.reshuffle();
    }

    fn set_log_enabled(&mut self, log_enabled: bool) {
        self.inner.set_log_enabled(log_enabled);
    }
}
