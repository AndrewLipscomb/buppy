use thiserror::Error;

use crate::resources::resource_name;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Failed to create resource name - {}", .0)]
    ResourceName(#[from] resource_name::Error),
    #[error("Ensure enumeration '{}' cannot be parsed", .0)]
    ParseEnsure(String),
    #[error("Mode {} cannot be parsed into a mode format", .0)]
    ParseMode(String),
    #[error("Failed to {} on file {} - {}", .0, .1, .2)]
    FileOperation(&'static str, String, std::io::Error),
    #[error("User {} not found", .0)]
    MissingUser(String),
    #[error("Group {} not found", .0)]
    MissingGroup(String),
    #[error("Chown failed {}", .0)]
    Chown(std::io::Error),
    #[error("No content was provided")]
    NoContent,
    #[error("{}", .0)]
    InnerError(Box<dyn std::error::Error>),
}
