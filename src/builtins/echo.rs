use crate::builtins::CommandResult;

pub fn echo(args: &[&str]) -> CommandResult {
    for (i, a) in args.iter().enumerate() {
        if i > 0 {
            print!(" ");
        }
        print!("{}", a)
    }
    println!();
    CommandResult::ExitCode(0)
}
