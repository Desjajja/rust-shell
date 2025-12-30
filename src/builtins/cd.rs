use std::path::PathBuf;
use std::fs;

use crate::builtins::CommandResult;

pub fn run(args: &[&str]) -> CommandResult {
    let path = match args.last() {
        Some(&path_str) => PathBuf::from(path_str),
        None => std::env::home_dir().unwrap_or(PathBuf::new()),
    };
    match fs::canonicalize(&path) {
        Ok(_) => {
            std::env::set_current_dir(&path).map_or(
                CommandResult::ExitCode(1),
                |()| CommandResult::ExitCode(0)
            )
        },
        Err(_) => {
            println!("cd: {}: No such file or directory", path.display());
            CommandResult::ExitCode(1)
        },
    }
}
