use std::path::{Path, PathBuf};

use crate::builtins::CommandResult;

pub fn run(args: &[&str]) -> CommandResult {
    let path = match args.last() {
        Some(path_str) => Path::new(path_str),
        None => &std::env::home_dir().unwrap_or(PathBuf::new()),
    };
    match std::env::set_current_dir(path) {
        Ok(_) => CommandResult::ExitCode(0),
        Err(_) => {
            println!("cd: {}: No such file or directory", path.display());
            CommandResult::ExitCode(1)
        }
    }
}
