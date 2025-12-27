pub mod echo;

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
    "echo" => echo::echo,
    "exit" => |_| CommandResult::ExitShell,
    "type" => |args: &[&str]| {
        if let Some(cmd) = args.get(0) {
            if BUILTINS.contains(cmd) {
                println!("{} is a shell builtin", cmd);
            } else {
                println!("{}: not found", cmd);
            }
        } else {
            println!()
        }
        CommandResult::ExitCode(0)
    },
}