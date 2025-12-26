pub mod echo;

pub fn run(name: &str, args: &[&str]) {
    match name {
        "echo" => echo::echo(args),
        _ => {
            // Prints the "<command>: command not found" message
            println!("{}: command not found", name)
        }
    }
}
