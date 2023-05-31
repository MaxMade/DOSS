use crate::error;

/// Generic interface to register health/validity checks.
pub trait CheckHealth {
    /// Perform health checks.
    fn check_health(&self) -> Result<(), error::ParserError>;
}
