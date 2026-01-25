use rand::{rng, seq::SliceRandom};

use crate::{
    card::Card,
    game::{Player, PlayerState},
    strategy::HitOrStay,
};

#[derive(Clone)]
pub struct EVWithLookahead {
    pub name: String,
    bias: f32,
    depth: i32,
}
impl EVWithLookahead {
    pub fn new(bias: f32, depth: i32) -> Self {
        Self {
            name: format!(
                "expected value with lookahead (bias: {:.2}, max depth: {})",
                bias, depth
            ),
            bias,
            depth,
        }
    }
    pub fn hit_or_stay(&self, log: bool, player: &Player, draw_pile: &Vec<Card>) -> HitOrStay {
        let ev_normal = get_ev_normal(player, draw_pile);

        let ev = calc_ev(player, draw_pile, self.depth) - player.get_score() as f32;
        let choice = if ev > self.bias {
            HitOrStay::Hit
        } else {
            HitOrStay::Stay
        };
        if log {
            println!(
                "  expected value: {:+.2} > {:.2} => {:?} \t\t ev normal: {}",
                ev, self.bias, choice, ev_normal
            );
        }
        choice
    }
}

pub fn calc_ev(player: &Player, deck: &Vec<Card>, max_depth: i32) -> f32 {
    let mut ev_sum = 0.0;
    let mut ev_count = 0;
    let mut deck = deck.clone();
    let max_depth = deck.len().min(max_depth as usize) as i32;
    for _ in 0..1_000 {
        let player = player.clone();
        deck.shuffle(&mut rng());

        let ev_score = calc_ev_after_hit(&player, &deck, max_depth);
        ev_sum += ev_score;
        ev_count += 1;
    }
    ev_sum / ev_count as f32
}

fn calc_ev_after_hit(player: &Player, deck: &[Card], depth: i32) -> f32 {
    if deck.is_empty() {
        return player.get_score() as f32;
    }
    // what would happen if i hit:
    let card = &deck[0];
    let mut hit_player = player.clone();
    match card {
        Card::Num0
        | Card::Num1
        | Card::Num2
        | Card::Num3
        | Card::Num4
        | Card::Num5
        | Card::Num6
        | Card::Num7
        | Card::Num8
        | Card::Num9
        | Card::Num10
        | Card::Num11
        | Card::Num12 => {
            if hit_player.numbers.has_number(card.value()) {
                if !hit_player.has_second_chance {
                    hit_player.state = PlayerState::Bust;
                }
                hit_player.has_second_chance = false;
            } else {
                hit_player.numbers.add(card.value());
            }
            if hit_player.numbers.count == 7 {
                hit_player.state = PlayerState::Flip7;
            }
        }
        Card::Plus2 | Card::Plus4 | Card::Plus6 | Card::Plus8 | Card::Plus10 => {
            hit_player.bonus_points += card.value();
        }
        Card::TimesTwo => {
            hit_player.has_times_two = true;
        }
        Card::Freeze => (),
        Card::FlipThree => (),
        Card::SecondChange => {
            hit_player.has_second_chance = true;
        }
    }
    match hit_player.state {
        PlayerState::Active => {
            if depth > 0 {
                calc_ev_after_hit(&hit_player, &deck[1..], depth - 1)
            } else {
                hit_player.get_score() as f32
            }
        }
        PlayerState::Bust => 0.0,
        PlayerState::Flip7 => hit_player.get_score() as f32,
        PlayerState::Stay => unreachable!(),
    }
}

fn get_ev_normal(player: &Player, draw_pile: &Vec<Card>) -> f32 {
    let mut ev_sum = 0;
    let current_score = player.get_score();
    for card in draw_pile.iter() {
        match card {
            Card::Num0
            | Card::Num1
            | Card::Num2
            | Card::Num3
            | Card::Num4
            | Card::Num5
            | Card::Num6
            | Card::Num7
            | Card::Num8
            | Card::Num9
            | Card::Num10
            | Card::Num11
            | Card::Num12 => {
                if player.numbers.has_number(card.value()) {
                    if player.has_second_chance {
                        ev_sum += current_score;
                    } else {
                        ev_sum += 0;
                    }
                } else {
                    ev_sum += current_score + card.value();
                    // this card would flip 7
                    if player.numbers.count == 6 {
                        ev_sum += 15;
                    }
                }
            }
            Card::Plus2 | Card::Plus4 | Card::Plus6 | Card::Plus8 | Card::Plus10 => {
                ev_sum += current_score + card.value();
            }
            Card::TimesTwo => {
                ev_sum += player.numbers.score as i32 * 2 + player.bonus_points;
            }
            Card::Freeze | Card::FlipThree | Card::SecondChange => {
                ev_sum += current_score;
            }
        }
    }
    let expected_value = (ev_sum as f32 / draw_pile.len() as f32) - current_score as f32;
    expected_value
}
