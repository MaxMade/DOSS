use crate::error;

pub trait CheckHealth {
    /// Generic interface to register health/validity checks.
    fn check_health(&self) -> Result<(), error::ParserError>;
}
