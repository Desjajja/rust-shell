#[allow(unused_imports)]
use std::io::{self, Write};
mod builtins;

fn main() {
    // REPL
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        // read user input
        let mut input = String::new();
        io::stdin().read_line( &mut input).unwrap();
        
        let line = input.trim();
        if line.is_empty() {continue;}

        let mut parts = line.split_whitespace();
        let command = parts.next().unwrap();
        let args: Vec<_> = parts.collect();

        if command == "exit" {break;}
        
        builtins::run(command, &args)
    }
}
