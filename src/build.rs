use std::{fs, path::Path, process::Command, time::Duration};

use indicatif::ProgressBar;

use crate::{console_bar::ConsoleBar, manifest::{Manifest, RepoType}, result::FetchResult};

pub fn build_cxx(file_path: &Path, manifest: &Manifest) -> FetchResult {

    match manifest.repo_type {
        RepoType::SingleHeader => {
            return Ok(());
        },
        _ => {},
    }

    let name = &manifest.name;

    let build_commands = if let Some(bc) = &manifest.build_commands {
        bc
    } else {
        return Err(String::from("Manifest file is missing build commands"));
    };

    for cmd in build_commands {
        for arg in &cmd.args {
            let (replace_file, replace_name) = {
                (arg.borrow().contains("$FPATH"),
                arg.borrow().contains("$NAME"))
            };
            if replace_file {
                let a = {
                    &arg.borrow().to_owned()
                };
                *arg.borrow_mut() = a.replace("$FPATH", file_path.as_os_str().to_str().unwrap_or_default());
            }
            if replace_name {
                let a = {
                    &arg.borrow().to_owned()
                };
                *arg.borrow_mut() = a.replace("$NAME", &name);
            }
        }
        let args = cmd.args.iter()
            .map(|s| s.borrow().to_owned())
            .collect::<Vec<_>>();
        let mut command = Command::new(&cmd.command);
        command.args(args);

        // println!("{:?}", command);
        
        // TODO: find a way to get this to log better
        let bar = ConsoleBar::new(&cmd.hint);
        command.output().unwrap();
        bar.finish();
    }

    // clean up - assume within the build dir there is a subdirectory of the package name
    // and within that there is a temp/ and temp/build dirs
    let mut path = file_path.to_path_buf();
    path.push(&name);
    fs::remove_dir_all(path).unwrap();

    Ok(())
}