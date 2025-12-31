use crate::builtins::BUILTINS;
use std::collections::HashSet;

pub fn get_completions(input: &str) -> Vec<String> {
    let mut parts = input.trim().split_whitespace();
    let first_part = parts.next().unwrap_or("");
    let args: Vec<&str> = parts.collect();

    // Use a set to deduplicate candidates that may come from multiple sources
    let mut seen = HashSet::new();

    if args.is_empty() {
        // Helper to add completion with trailing space (deduplicated)
        let mut add_completion = |s: String| {
            seen.insert(s + " ");
        };

        // Complete command names for builtins and executables in $PATH
        for &cmd in BUILTINS {
            if cmd.starts_with(first_part) {
                add_completion(cmd.to_string());
            }
        }
        if let Ok(path_var) = std::env::var("PATH") {
            for dir in std::env::split_paths(&path_var) {
                if let Ok(entries) = std::fs::read_dir(dir) {
                    for entry in entries.flatten() {
                        let file_name = entry.file_name();
                        let file_name_str = file_name.to_string_lossy();
                        if file_name_str.starts_with(first_part) {
                            add_completion(file_name_str.to_string());
                        }
                    }
                }
            }
        }

        // Completions for executables in current directory
        if let Ok(entries) = std::fs::read_dir(".") {
            for entry in entries.flatten() {
                let file_name = entry.file_name();
                let file_name_str = file_name.to_string_lossy();
                if file_name_str.starts_with(first_part) {
                    add_completion(file_name_str.to_string());
                }
            }
        }

        // Convert to a sorted Vec for deterministic ordering
        let mut completions: Vec<String> = seen.into_iter().collect();
        completions.sort();
        return completions;
    } else {
        // Future enhancement: complete arguments based on the command
    }

    Vec::new()
}