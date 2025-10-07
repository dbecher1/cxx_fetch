use std::cell::RefCell;

use serde::{Deserialize, Serialize};

/// Represents one line of a command
#[derive(Serialize, Deserialize, Debug)]
pub(crate) struct Cmd {
    pub(crate) command: String,
    pub(crate) hint: String,
    pub(crate) args: Vec<RefCell<String>>,
}

impl Default for Cmd {
    fn default() -> Self {
        let command = String::from("g++");
        let hint = String::from("hint");
        let args = vec!["-c", "test.c", "-o", "test"];
        let args = args.into_iter()
            .map(|s| RefCell::new(s.to_owned()))
            .collect::<Vec<_>>();

        Self {
            command,
            hint,
            args,
        }
    }
}
