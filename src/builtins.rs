pub mod echo;
pub mod r#type;

#[derive(Debug, PartialEq)]
pub enum CommandResult {
    ExitCode(i32), // 0: success
    ExitShell,
}

macro_rules! define_builtins {
    ($($name:literal => $handler:expr),* $(,)?) => {
        const BUILTINS: &[&str] = &[$($name),*];

        pub fn run(name: &str, args: &[&str]) -> Option<CommandResult> {
            match name {
                $($name => Some($handler(args)),)*
                _ => None,
            }
        }
    };
}

define_builtins! {
    "echo" => echo::run,
    "exit" => |_| CommandResult::ExitShell,
    "type" => r#type::run,
}