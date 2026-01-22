#[derive(Debug, PartialEq, Eq, Clone, Hash)]
pub enum Card {
    Num0,
    Num1,
    Num2,
    Num3,
    Num4,
    Num5,
    Num6,
    Num7,
    Num8,
    Num9,
    Num10,
    Num11,
    Num12,
    Plus2,
    Plus4,
    Plus6,
    Plus8,
    Plus10,
    TimesTwo,
    Freeze,
    FlipThree,
    SecondChange,
}

impl Card {

    #[rustfmt::skip]
    pub const FULL_DECK: [Card; 94] = const {
        use Card::*;
        [
            Num0,
            Num1,
            Num2, Num2,
            Num3, Num3, Num3,
            Num4, Num4, Num4, Num4, 
            Num5, Num5, Num5, Num5, Num5, 
            Num6, Num6, Num6, Num6, Num6, Num6, 
            Num7, Num7, Num7, Num7, Num7, Num7, Num7, 
            Num8, Num8, Num8, Num8, Num8, Num8, Num8, Num8, 
            Num9, Num9, Num9, Num9, Num9, Num9, Num9, Num9, Num9, 
            Num10, Num10, Num10, Num10, Num10, Num10, Num10, Num10, Num10, Num10, 
            Num11, Num11, Num11, Num11, Num11, Num11, Num11, Num11, Num11, Num11, Num11, 
            Num12, Num12, Num12, Num12, Num12, Num12, Num12, Num12, Num12, Num12, Num12, Num12, 
            Plus2, Plus4, Plus6, Plus8, Plus10, TimesTwo,
            Freeze, Freeze, Freeze, 
            FlipThree, FlipThree, FlipThree, 
            SecondChange, SecondChange, SecondChange
        ]
    };

    pub fn is_number_card(&self) -> bool {
        match self {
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
            | Card::Num12 => true,
            Card::Plus2
            | Card::Plus4
            | Card::Plus6
            | Card::Plus8
            | Card::Plus10
            | Card::TimesTwo
            | Card::Freeze
            | Card::FlipThree
            | Card::SecondChange => false,
        }
    }
    pub fn value(&self) -> i32 {
        match self {
            Card::Num0 => 0,
            Card::Num1 => 1,
            Card::Num2 => 2,
            Card::Num3 => 3,
            Card::Num4 => 4,
            Card::Num5 => 5,
            Card::Num6 => 6,
            Card::Num7 => 7,
            Card::Num8 => 8,
            Card::Num9 => 9,
            Card::Num10 => 10,
            Card::Num11 => 11,
            Card::Num12 => 12,
            Card::Plus2 => 2,
            Card::Plus4 => 4,
            Card::Plus6 => 6,
            Card::Plus8 => 8,
            Card::Plus10 => 10,
            Card::TimesTwo => 0,
            Card::Freeze => 0,
            Card::FlipThree => 0,
            Card::SecondChange => 0,
        }
    }
    pub fn is_times_two(&self) -> bool{
        self == &Card::TimesTwo
    }
    pub fn is_second_chance(&self) -> bool{
        self == &Card::SecondChange
    }
}
