use std::{cell::RefCell, ffi::OsString, fs, path::PathBuf};

use cmd::Cmd;
use serde::{Deserialize, Serialize};

mod try_fetch_manifest;
mod cmd;
mod repo_type;

pub use try_fetch_manifest::try_fetch_manifest;
pub use repo_type::RepoType;

#[derive(Deserialize, Debug)]
pub struct Manifest {
    pub(crate) name: String, // name of the directory
    pub(crate) file_name: Option<OsString>, // name of the file if saving 1 file
    pub(crate) repo: PathBuf,
    pub(crate) repo_type: RepoType,
    pub(crate) compression: Option<String>, // TODO make enum
    pub(crate) build_commands: Option<Vec<Cmd>>,
}

impl Default for Manifest {
    fn default() -> Self {
        let name = "foo".to_owned();
        let file_name = Some(OsString::from("bar"));
        let repo = PathBuf::from("https://www.test.url/repo/foo");
        let repo_type = RepoType::ERROR;
        let compression = Some("zip".to_owned());
        let build_commands = Some(vec![Cmd::default(), Cmd::default(), Cmd::default()]);

        Self {
            name,
            file_name,
            repo,
            repo_type,
            compression,
            build_commands,
        }
    }
}