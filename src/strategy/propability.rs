use crate::{
    game::{Card, full_deck},
    strategy::{HitOrStay, Strategy},
};

#[derive(Clone)]
pub struct Propability {
    name: String,
    propability: f32,
    deck: Vec<CardData>,
    log: bool,
}
impl Propability {
    pub fn hit_when_bust_propability_lower_than(propability: f32) -> Self {
        Self {
            name: format!("Propability {:.0}%", propability * 100.0),
            propability,
            deck: full_deck()
                .into_iter()
                .map(|c| CardData {
                    card: c,
                    state: CardState::DrawPile,
                })
                .collect(),
            log: false,
        }
    }
}
impl Strategy for Propability {
    fn name<'a>(&'a self) -> &'a str {
        &self.name
    }
    fn hit_or_stay(&self, hand: &Vec<Card>) -> HitOrStay {
        let cards_remaining = self
            .deck
            .iter()
            .filter(|c| c.state == CardState::DrawPile)
            .count();
        let cards_that_would_bust: usize = hand
            .iter()
            .filter(|c| c.is_number_card())
            .map(|c| {
                self.deck
                    .iter()
                    .filter(|d| d.state == CardState::DrawPile && &d.card == c)
                    .count()
            })
            .sum();
        let bust_chance = cards_that_would_bust as f32 / cards_remaining as f32 * 100.0;
        if self.log {
            println!("  cards remaining: {}", cards_remaining);
            println!("  cards that would bust: {}", cards_that_would_bust);
            println!("  bust chance: {}%", bust_chance);
        }
        HitOrStay::Hit
    }

    fn clone_box(&self) -> Box<dyn Strategy> {
        Box::new(self.clone())
    }

    fn card_drawn(&mut self, drawn_card: Card) {
        if self.log {
            println!("  Card Drawn: {:?}", drawn_card);
        }
        let card = self
            .deck
            .iter_mut()
            .find(|c| c.card == drawn_card && c.state == CardState::DrawPile);
        if let Some(card) = card {
            card.state = CardState::InHand;
        } else {
            panic!(
                "The card {:?} was just drawn but player '{}' doesnt have it in its draw file",
                drawn_card, self.name
            )
        }
    }

    fn card_discarded(&mut self, discarded_card: Card) {
        if self.log {
            println!("  Card Discarded: {:?}", discarded_card);
        }
        let card = self
            .deck
            .iter_mut()
            .find(|c| c.card == discarded_card && c.state != CardState::DiscardPile);
        if let Some(card) = card {
            card.state = CardState::DiscardPile;
        } else {
            panic!(
                "The card {:?} was just discarded but player '{}' already has it discarded",
                discarded_card, self.name
            )
        }
    }

    fn reshuffle(&mut self) {
        if self.log {
            println!("  reshuffle");
            println!(
                "  cards in draw pile: {}",
                self.deck
                    .iter()
                    .filter(|c| c.state == CardState::DrawPile)
                    .count()
            );
            println!(
                "  cards in discard: {}",
                self.deck
                    .iter()
                    .filter(|c| c.state == CardState::DiscardPile)
                    .count()
            );
        }
        for card in self.deck.iter_mut() {
            if card.state == CardState::DiscardPile {
                card.state = CardState::DrawPile
            }
        }
        if self.log {
            println!("  after shuffle");
            println!(
                "  cards in draw pile: {}",
                self.deck
                    .iter()
                    .filter(|c| c.state == CardState::DrawPile)
                    .count()
            );
            println!(
                "  cards in discard: {}",
                self.deck
                    .iter()
                    .filter(|c| c.state == CardState::DiscardPile)
                    .count()
            );
        }
    }

    fn set_log_enabled(&mut self, log_enabled: bool) {
        self.log = log_enabled;
    }
}

#[derive(Clone)]
struct CardData {
    card: Card,
    state: CardState,
}

#[derive(Clone, PartialEq, Eq)]
enum CardState {
    DrawPile,
    DiscardPile,
    InHand,
}
