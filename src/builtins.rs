pub mod echo;
pub mod r#type;
pub mod pwd;
pub mod cd;

#[derive(Debug, PartialEq)]
pub enum CommandResult {
    ExitCode(i32), // 0: success
    ExitShell,
}

macro_rules! define_builtins {
    ($($name:literal => $handler:expr),* $(,)?) => {
        pub const BUILTINS: &[&str] = &[$($name),*];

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
    "type" => r#type::run,
    "pwd"  => pwd::run,
    "cd"   => cd::run,
    "exit" => |_| CommandResult::ExitShell,
}