use std::io::Read;
use std::io::Write;
use std::os::unix::fs::MetadataExt;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::fs::chown;
use users::{get_group_by_name, get_user_by_name};

use crate::resources::files::ensure::FileEnsure;
use crate::resources::files::error::Error;

#[derive(Debug)]
pub struct FileDesiredState {
    pub ensure: FileEnsure,
    pub owner: String,
    pub group: String,
    pub mode: String,
    pub content: String,
    pub path: String,
}

impl FileDesiredState {
    pub fn enact(&self) -> Result<bool, Error> {
        let current_state = self.current_state()?;
        match self.ensure {
            FileEnsure::Absent => self.remove_file(current_state),
            FileEnsure::Present => self.upsert_file(current_state),
        }
    }

    fn current_state(&self) -> Result<FileCurrentState, Error> {
        match std::fs::File::open(&self.path) {
            Ok(mut file) => {
                let mut content = vec![];
                file.read_to_end(&mut content)
                    .map_err(|e| Error::FileOperation("open", self.path.clone(), e))?;
                let metadata = file
                    .metadata()
                    .map_err(|e| Error::FileOperation("get metadata", self.path.clone(), e))?;
                let permissions = metadata.permissions();

                let uid = metadata.uid();
                let gid = metadata.gid();
                let mode = permissions.mode();
                Ok(FileCurrentState::Present {
                    owner: uid,
                    group: gid,
                    mode,
                    content,
                })
            }
            Err(_) => Ok(FileCurrentState::Absent),
        }
    }

    fn remove_file(&self, current_state: FileCurrentState) -> Result<bool, Error> {
        match current_state {
            FileCurrentState::Absent => Ok(false),
            FileCurrentState::Present { .. } => {
                std::fs::remove_file(&self.path)
                    .map_err(|e| Error::FileOperation("delete", self.path.clone(), e))?;
                Ok(true)
            }
        }
    }

    fn upsert_file(&self, current_state: FileCurrentState) -> Result<bool, Error> {
        let mut changed_anything = false;

        // Write content
        if current_state.content_different(&self.content) {
            // Write contents to the file, create if not exists, truncate if exists
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(&self.path)
                .map_err(|e| Error::FileOperation("open", self.path.clone(), e))?;
            file.write_all(self.content.as_bytes())
                .map_err(|e| Error::FileOperation("write", self.path.clone(), e))?;
            changed_anything = true;
        }

        // Set file mode
        let mode =
            u32::from_str_radix(&self.mode, 8).map_err(|_| Error::ParseMode(self.mode.clone()))?;
        if current_state.mode_different(mode) {
            std::fs::set_permissions(&self.path, std::fs::Permissions::from_mode(mode))
                .map_err(|e| Error::FileOperation("permissions", self.path.clone(), e))?;
            changed_anything = true;
        }

        // Lookup owner and group
        let user = get_user_by_name(&self.owner)
            .ok_or_else(|| Error::MissingUser(self.owner.clone()))?
            .uid();
        let group = get_group_by_name(&self.group)
            .ok_or_else(|| Error::MissingGroup(self.group.clone()))?
            .gid();

        // Set owner and group
        if current_state.owner_different(user) || current_state.group_different(group) {
            chown(&self.path, Some(user), Some(group)).map_err(|e| Error::Chown(e))?;
            changed_anything = true;
        }

        Ok(changed_anything)
    }
}

#[derive(Debug)]
pub enum FileCurrentState {
    Absent,
    Present {
        owner: u32,
        group: u32,
        mode: u32,
        content: Vec<u8>,
    },
}

impl FileCurrentState {
    pub fn owner_different(&self, new_value: u32) -> bool {
        if let FileCurrentState::Present { owner, .. } = self {
            return *owner != new_value;
        }
        false
    }

    pub fn group_different(&self, new_value: u32) -> bool {
        if let FileCurrentState::Present { group, .. } = self {
            return *group != new_value;
        }
        false
    }

    pub fn mode_different(&self, new_value: u32) -> bool {
        if let FileCurrentState::Present { mode, .. } = self {
            return *mode != new_value;
        }
        false
    }

    pub fn content_different(&self, new_content: &String) -> bool {
        if let FileCurrentState::Present { content, .. } = self {
            let new_content_bytes = new_content.as_bytes();
            return content != new_content_bytes;
        }
        false
    }
}
