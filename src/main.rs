#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    // REPL
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        // read user input
        let mut command = String::new();
        io::stdin().read_line( &mut command).unwrap();
        let command = command.trim();
        if command == "exit" {
            break
        }
        // Prints the "<command>: command not found" message
        println!("{}: command not found", command.trim())
    }
}
