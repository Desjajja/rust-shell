use is_executable::IsExecutable;

use crate::builtins::{BUILTINS, CommandResult};

pub fn run(args: &[&str]) -> CommandResult {
    if let Some(cmd) = args.get(0) {
        if BUILTINS.contains(cmd) {
            println!("{} is a shell builtin", cmd);
            return CommandResult::ExitCode(0);
        } // Check $PATH for executable
        if let Ok(path_var) = std::env::var("PATH") {
            for dir in std::env::split_paths(&path_var) {
                let candidate = dir.join(cmd);
                if candidate.exists() && candidate.is_file() && candidate.is_executable() {
                    println!("{} is {}", cmd, candidate.display());
                    return CommandResult::ExitCode(0);
                }
            }
        } // Not found
        println!("{}: not found", cmd);
    } else {
        println!()
    }
    CommandResult::ExitCode(0)
}
