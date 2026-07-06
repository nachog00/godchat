#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::Display, strum::EnumString)]
#[strum(serialize_all = "lowercase")]
pub enum Tier {
    Critical,
    Active,
    Side,
    Idea,
}
