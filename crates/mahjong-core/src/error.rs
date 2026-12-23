use std::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RuleError {
    WrongPhase(&'static str),
    NotYourTurn,
    TileNotInHand,
    IllegalClaim(&'static str),
    IllegalKong(&'static str),
    NotWinningHand,
    BelowMinimumFan { got: u32, required: u32 },
    AlreadyResponded,
    NoFlowerInHand,
}

impl fmt::Display for RuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RuleError::WrongPhase(msg) => write!(f, "wrong phase: {msg}"),
            RuleError::NotYourTurn => write!(f, "not your turn"),
            RuleError::TileNotInHand => write!(f, "tile not in hand"),
            RuleError::IllegalClaim(msg) => write!(f, "illegal claim: {msg}"),
            RuleError::IllegalKong(msg) => write!(f, "illegal kong: {msg}"),
            RuleError::NotWinningHand => write!(f, "hand is not a winning Mahjong hand"),
            RuleError::BelowMinimumFan { got, required } => {
                write!(f, "hand worth {got} fan, minimum required is {required}")
            }
            RuleError::AlreadyResponded => write!(f, "player already responded to claim window"),
            RuleError::NoFlowerInHand => write!(f, "no flower tile to replace"),
        }
    }
}

impl std::error::Error for RuleError {}
