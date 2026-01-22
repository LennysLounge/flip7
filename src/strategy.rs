#[derive(Clone)]
pub enum Strategy {
    AlwaysHit,
}

impl Strategy {
    pub fn name(&self) -> &str {
        match self {
            Strategy::AlwaysHit => "always hit",
        }
    }

    pub fn hit_or_stay(&self) -> HitOrStay {
        match self {
            Strategy::AlwaysHit => HitOrStay::Hit,
        }
    }
}

#[derive(Debug)]
pub enum HitOrStay {
    Hit,
    Stay,
}
