pub mod mock;
pub mod x_archive;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ProviderError {
    #[error("Handle @{0} hasn't joined twinder yet")]
    NotFound(String),
    #[error("Invalid payload: {0}")]
    Parse(String),
    #[error("Handle @{0} is already claimed — provide its private edit key to update or remove it")]
    Forbidden(String),
}

/// Normalize user-entered handles: strip leading `@`, trim whitespace, lowercase.
pub fn normalize_handle(raw: &str) -> String {
    raw.trim().trim_start_matches('@').to_lowercase()
}
