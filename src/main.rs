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

use std::cell::{Cell, RefCell};

struct ShellCompleter {
    last_prefix: RefCell<String>,
    tab_count: Cell<u8>,
}

impl ShellCompleter {
    fn new() -> Self {
        ShellCompleter { last_prefix: RefCell::new(String::new()), tab_count: Cell::new(0) }
    }
}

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

        // If there are no matches, ring the bell and reset state
        if pairs.is_empty() {
            eprint!("\x07");
            self.last_prefix.replace(String::new());
            self.tab_count.set(0);
            return Ok((start, Vec::new()));
        }

        // If exactly one match, return it and reset tab state
        if pairs.len() == 1 {
            self.last_prefix.replace(String::new());
            self.tab_count.set(0);
            return Ok((start, pairs));
        }

        // More than one match: compute longest common prefix (LCP)
        let mut names: Vec<String> = pairs.iter()
            .map(|p| p.replacement.trim_end().trim_start_matches("$ ").to_string())
            .collect();
        names.sort();

        // Compute LCP using helper in completions.rs
        let names_ref: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
        let lcp = crate::completions::longest_common_prefix(&names_ref);

        // If LCP extends beyond the current prefix, return a completion to the LCP
        if lcp.len() > prefix.len() {
            // Do not append a trailing space here; the LCP may still be ambiguous
            let repl = lcp.to_string();
            // Remember the completed prefix so a subsequent Tab can list candidates
            self.last_prefix.replace(repl.clone());
            self.tab_count.set(1);
            return Ok((start, vec![Pair { display: repl.clone(), replacement: repl.clone() }]));
        }

        // LCP did not extend the prefix; fall back to two-stage behavior
        let last = self.last_prefix.borrow().clone();
        if last == prefix {
            // Second consecutive Tab: print sorted matches, then show prompt + prefix
            // Ensure matches appear on a new line, then re-print the prompt and prefix
            print!("\n{}\n$ {}", names.join("  "), prefix);
            use std::io::Write as _;
            let _ = std::io::stdout().flush();

            // Reset tab tracking
            self.last_prefix.replace(String::new());
            self.tab_count.set(0);
            return Ok((start, Vec::new()));
        } else {
            // First Tab: ring the bell and record the prefix
            eprint!("\x07");
            self.last_prefix.replace(prefix.to_string());
            self.tab_count.set(1);
            return Ok((start, Vec::new()));
        }
    }
}

fn main() {
    // Use rustyline Editor for input with Tab completion
    let mut rl = Editor::<ShellCompleter, rustyline::history::FileHistory>::new()
        .expect("failed to create rustyline editor");
    rl.set_helper(Some(ShellCompleter::new()));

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
