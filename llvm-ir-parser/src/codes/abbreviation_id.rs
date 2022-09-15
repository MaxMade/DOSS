use std::fmt::Display;

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum AbbreviationID {
    EndBlock,
    EnterSubblock,
    DefineAbbreviation,
    UnabbreviatedRecord,
    AbbreviatedRecord(usize),
}

impl Display for AbbreviationID {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AbbreviationID::EndBlock => write!(f, "EndBlock"),
            AbbreviationID::EnterSubblock => write!(f, "EnterSubblock"),
            AbbreviationID::DefineAbbreviation => write!(f, "DefineAbbreviation"),
            AbbreviationID::UnabbreviatedRecord => write!(f, "UnabbreviatedRecord"),
            AbbreviationID::AbbreviatedRecord(id) => write!(f, "AbbreviatedRecord({})", id),
        }
    }
}

impl From<usize> for AbbreviationID {
    fn from(id: usize) -> Self {
        match id {
            0 => Self::EndBlock,
            1 => Self::EnterSubblock,
            2 => Self::DefineAbbreviation,
            3 => Self::UnabbreviatedRecord,
            id => Self::AbbreviatedRecord(id),
        }
    }
}
