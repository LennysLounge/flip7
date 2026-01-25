use crate::{card::Card, game::Player, strategy::HitOrStay};

#[derive(Clone)]
pub struct EVMod {
    pub name: String,
    bias: f32,
    correction: i32,
}
impl EVMod {
    pub fn new(bias: f32, correction: i32) -> Self {
        Self {
            name: format!(
                "expected value modified (bias: {:.2}, correction: {})",
                bias, correction
            ),
            bias,
            correction,
        }
    }
    pub fn hit_or_stay(&self, log: bool, player: &Player, draw_pile: &Vec<Card>) -> HitOrStay {
        let mut ev_sum = 0;
        let mut bust_count = 0;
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
                            bust_count += 1;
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
                    ev_sum += current_score + self.correction;
                }
            }
        }
        let expected_value = (ev_sum as f32 / draw_pile.len() as f32) - current_score as f32;
        let choice = if expected_value > self.bias {
            HitOrStay::Hit
        } else {
            HitOrStay::Stay
        };
        if log {
            println!(
                "  expected value: {:.2} > {:.2} => {:?}, bust count: {} / {}",
                expected_value,
                self.bias,
                choice,
                bust_count,
                draw_pile.len()
            );
        }
        choice
    }
}
