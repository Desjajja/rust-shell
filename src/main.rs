#[allow(unused_imports)]
use std::io::{self, Write};

use crate::builtins::CommandResult;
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

        
        match builtins::run(command, &args) {
            Some(CommandResult::ExitShell) => break,
            Some(CommandResult::ExitCode(code)) => {
                if code != 0 {
                    eprint!("Command failed with code {}", code);
                }
            }
            None => {
                println!("{}: command not found", command)
            },
        } 
    }
}
