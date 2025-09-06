use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::fs::chown;
use thiserror::Error;
use users::{get_group_by_name, get_user_by_name};

use crate::{
    files::parse_input::FileParseInput,
    variables::{ParseVariable, VariableMap, VariableValue, parse_resource::ParseResource},
};

#[derive(Debug)]
pub enum FileEnsure {
    Present,
    Absent,
}

impl ParseVariable for FileEnsure {
    type Error = Error;
    fn parse_variable(value: VariableValue, variables: &VariableMap) -> Result<Self, Self::Error> {
        let string_value =
            String::parse_variable(value, variables).map_err(|e| Error::InnerError(Box::new(e)))?;

        match string_value.as_str() {
            "present" => Ok(FileEnsure::Present),
            "absent" => Ok(FileEnsure::Absent),
            _ => Err(Error::ParseEnsure(string_value)),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("Ensure enumeration {} cannot be parsed", .0)]
    ParseEnsure(String),
    #[error("Filename {} cannot be parsed", .0)]
    ParseFilename(String),
    #[error("Owner {} cannot be parsed", .0)]
    ParseOwner(String),
    #[error("Group {} cannot be parsed", .0)]
    ParseGroup(String),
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

#[derive(Debug)]
pub struct FileResource {
    ensure: FileEnsure,
    filename: std::path::PathBuf,
    owner: String,
    group: String,
    mode: String,
    content: String,
}

impl FileResource {
    pub fn enact(&self) -> Result<(), Error> {
        match self.ensure {
            FileEnsure::Absent => self.remove_file(),
            FileEnsure::Present => self.upsert_file(),
        }
    }

    fn remove_file(&self) -> Result<(), Error> {
        let filename = self.filename.to_str().unwrap();
        std::fs::remove_file(self.filename.clone())
            .map_err(|e| Error::FileOperation("delete", filename.to_string(), e))
    }

    fn upsert_file(&self) -> Result<(), Error> {
        let filename = self.filename.to_str().unwrap();

        // Write contents to the file, create if not exists, truncate if exists
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&self.filename)
            .map_err(|e| Error::FileOperation("open", filename.to_string(), e))?;

        file.write_all(self.content.as_bytes())
            .map_err(|e| Error::FileOperation("write", filename.to_string(), e))?;

        // Set file mode
        let mode =
            u32::from_str_radix(&self.mode, 8).map_err(|_| Error::ParseMode(self.mode.clone()))?;
        std::fs::set_permissions(&self.filename, std::fs::Permissions::from_mode(mode))
            .map_err(|e| Error::FileOperation("permissions", filename.to_string(), e))?;

        // Lookup owner and group
        let user =
            get_user_by_name(&self.owner).ok_or_else(|| Error::MissingUser(self.owner.clone()))?;
        let group = get_group_by_name(&self.group)
            .ok_or_else(|| Error::MissingGroup(self.group.clone()))?;

        // Set owner and group
        chown(&self.filename, Some(user.uid()), Some(group.gid())).map_err(|e| Error::Chown(e))?;

        Ok(())
    }
}

impl ParseResource for FileResource {
    type Input = FileParseInput;
    type Error = Error;

    fn parse_resource(
        name: String,
        input: Self::Input,
        variables: &VariableMap,
    ) -> Result<Self, Self::Error> {
        let FileParseInput {
            ensure,
            filename,
            owner,
            group,
            mode,
            content,
        } = input;

        let content = content
            .map(|val| {
                String::parse_variable(val, variables).map_err(|e| Error::InnerError(Box::new(e)))
            })
            .transpose()?
            .ok_or_else(|| Error::NoContent)?;

        let ensure = ensure
            .map(|val| {
                FileEnsure::parse_variable(val, variables)
                    .map_err(|e| Error::InnerError(Box::new(e)))
            })
            .transpose()?
            .unwrap_or(FileEnsure::Absent);

        let filename_parse = filename
            .map(|val| {
                String::parse_variable(val, variables).map_err(|e| Error::InnerError(Box::new(e)))
            })
            .transpose()?
            .unwrap_or_else(|| name.clone());

        let filename = std::path::PathBuf::from(filename_parse);

        let owner = owner
            .map(|val| {
                String::parse_variable(val, variables).map_err(|e| Error::InnerError(Box::new(e)))
            })
            .transpose()?
            .unwrap_or_else(|| "root".into());

        let group = group
            .map(|val| {
                String::parse_variable(val, variables).map_err(|e| Error::InnerError(Box::new(e)))
            })
            .transpose()?
            .unwrap_or_else(|| "root".into());

        let mode = mode
            .map(|val| {
                String::parse_variable(val, variables).map_err(|e| Error::InnerError(Box::new(e)))
            })
            .transpose()?
            .unwrap_or_else(|| "0664".into());

        Ok(FileResource {
            ensure,
            filename,
            owner,
            group,
            mode,
            content,
        })
    }
}
