#[allow(unused_imports)]
use std::io::{self, Write};

use crate::builtins::CommandResult;
mod builtins;
mod parser;
mod completions;

use rustyline::Editor;
use rustyline::error::ReadlineError;
use rustyline::completion::{Completer, Pair};
use rustyline::hint::Hinter;
use rustyline::highlight::Highlighter;
use rustyline::validate::Validator;
use rustyline::Helper;
use rustyline::Context;

struct ShellCompleter;

impl Helper for ShellCompleter {}
impl Hinter for ShellCompleter {
    type Hint = String;
    fn hint(&self, line: &str, pos: usize, ctx: &Context<'_>) -> Option<Self::Hint> {
        let _ = (line, pos, ctx);
        None
    }
}
impl Highlighter for ShellCompleter {}
impl Validator for ShellCompleter {}

impl Completer for ShellCompleter {
    type Candidate = Pair;

    fn complete(&self, line: &str, pos: usize, _ctx: &Context<'_>) -> rustyline::Result<(usize, Vec<Pair>)> {
        // find start of current word
        let start = match line[..pos].rfind(|c: char| c.is_whitespace()) {
            Some(i) => i + 1,
            None => 0,
        };
        let prefix = &line[start..pos];

        let mut pairs = Vec::new();
        for s in crate::completions::get_completions(prefix) {
            pairs.push(Pair { display: s.clone(), replacement: s });
        }
        // The bell is produced by printing the bell character \x07 to the terminal. This typically produces an audible beep or visual flash, depending on the terminal settings.
        if pairs.is_empty() {
            eprint!("\x07");
        }
        Ok((start, pairs))
    }
}

fn main() {
    // Use rustyline Editor for input with Tab completion
    let mut rl = Editor::<ShellCompleter, rustyline::history::FileHistory>::new()
        .expect("failed to create rustyline editor");
    rl.set_helper(Some(ShellCompleter {}));

    loop {
        let readline = rl.readline("$ ");
        match readline {
            Ok(line) => {
                let line = line.trim().to_string();
                if line.is_empty() {
                    continue;
                }

                let _ = rl.add_history_entry(line.as_str());

                let parsed = parser::parse_line(&line);
                let mut parts = parsed.iter().map(|s| s.as_str());
                let command = parts.next().unwrap();
                let args: Vec<_> = parts.collect();

                match builtins::run(command, &args) {
                    Some(CommandResult::ExitShell) => break,
                    Some(CommandResult::ExitCode(_code)) => {},
                    None => {
                        match std::process::Command::new(command).args(&args).status() {
                            Ok(status) => {
                                let _code = status.code().unwrap_or(1);
                            }
                            Err(e) => match e.kind() {
                                io::ErrorKind::NotFound => println!("{}: command not found", command),
                                io::ErrorKind::PermissionDenied => println!("simple shell: permission denied: {}", command),
                                _ => println!("{}: {}", command, e),
                            },
                        }
                    }
                }
            }
            Err(ReadlineError::Interrupted) => {
                // Ctrl-C
                println!();
                continue;
            }
            Err(ReadlineError::Eof) => {
                // Ctrl-D
                break;
            }
            Err(err) => {
                println!("Error: {:?}", err);
                break;
            }
        }
    }
}
