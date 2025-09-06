use thiserror::Error;

use crate::variables::VariableValue;

#[derive(Debug)]
pub enum FileEnsure {
    Present,
    Absent,
}

// impl TryFrom<VariableValue> for FileEnsure {
//     fn try_from(value: VariableValue) -> Result<Self, Self::Error> {
//         match value {
//             VariableValue::String(val)
//         }
//     }
// }

#[derive(Debug, Error)]
pub enum Error {
    #[error("Ensure enumeration {} cannot be parsed", 0)]
    ParseEnsure(String),
    #[error("Filename {} cannot be parsed", 0)]
    ParseFilename(String),
    #[error("Owner {} cannot be parsed", 0)]
    ParseOwner(String),
    #[error("Group {} cannot be parsed", 0)]
    ParseGroup(String),
    #[error("Mode {} cannot be parsed", 0)]
    ParseMode(String),
}

#[derive(Debug)]
pub struct FileResource {
    ensure: FileEnsure,
    filename: std::path::PathBuf,
    owner: String,
    group: String,
    mode: String,
}
