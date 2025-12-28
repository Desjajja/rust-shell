use crate::builtins::CommandResult;

pub fn run(_args: &[&str]) -> CommandResult {
    match std::env::current_dir() {
        Ok(path) => {
            println!("{}", path.display());
            CommandResult::ExitCode(0)
        }
        Err(e) => {
            eprintln!("pwd: {}", e);
            CommandResult::ExitCode(1)
        }
    }
}
