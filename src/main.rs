#[allow(unused_imports)]
use std::io::{self, Write};

use crate::builtins::CommandResult;
mod builtins;
mod parser;

fn main() {
    // REPL
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        // read user input
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        let line = input.trim();
        if line.is_empty() {
            continue;
        }

        // let mut parts = line.split_whitespace();
        // let command = parts.next().unwrap();
        let parsed = parser::parse_line(line);
        // println!("parsed: {:?}", parsed);
        let mut parts = parsed.iter().map(|s| s.as_str());
        let command = parts.next().unwrap();
        let args: Vec<_> = parts.collect();

        match builtins::run(command, &args) {
            Some(CommandResult::ExitShell) => break,
            Some(CommandResult::ExitCode(_code)) => {
                // if code != 0 {
                //     eprint!("Command failed with code {}", code);
                // }
            }
            None => {
                // Try external command
                match std::process::Command::new(command).args(&args).status() {
                    Ok(status) => {
                        let _code = status.code().unwrap_or(1); // 1 means terminated by signal
                        // if code != 0 {
                        //     eprintln!("Command exited with code {}", code);
                        // }
                    }
                    Err(e) => match e.kind() {
                        io::ErrorKind::NotFound => println!("{}: command not found", command),
                        io::ErrorKind::PermissionDenied => {
                            println!("simple shell: permission denied: {}", command)
                        }
                        _ => println!("{}: {}", command, e),
                    },
                }
            }
        }
    }
}
