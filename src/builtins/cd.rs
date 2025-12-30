use std::fs;
use std::path::{Path, PathBuf};

use crate::builtins::CommandResult;

pub fn run(args: &[&str]) -> CommandResult {
    let mut path = match args.last() {
        Some(&path_str) => PathBuf::from(path_str),
        None => std::env::home_dir().unwrap_or(PathBuf::new()),
    };
    if path.starts_with("~") {
        let home = std::env::home_dir().unwrap_or(PathBuf::new());
        path = home.join(
            path.strip_prefix("~")
                .unwrap_or_else(|_| Path::new(""))
                .to_owned(),
        );
    }

    match fs::canonicalize(&path) {
        Ok(_) => std::env::set_current_dir(&path)
            .map_or(CommandResult::ExitCode(1), |()| CommandResult::ExitCode(0)),
        Err(_) => {
            println!("cd: {}: No such file or directory", path.display());
            CommandResult::ExitCode(1)
        }
    }
}
