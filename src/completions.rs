use crate::builtins::BUILTINS;
use std::{collections::HashSet, os::unix::fs::PermissionsExt};

/// Compute the longest common prefix (LCP) of a non-empty list of strings.
/// If `names` is empty, returns an empty string.
pub fn longest_common_prefix<'a>(names: &[&'a str]) -> &'a str {
    if names.is_empty() {
        return "";
    }

    let min = names.iter().min().unwrap();
    let max = names.iter().max().unwrap();

    let mut byte_pos = 0usize;
    for (a, b) in min.chars().zip(max.chars()) {
        if a != b {
            break;
        }
        byte_pos += a.len_utf8();
    }

    &min[..byte_pos]
}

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
                        // if file is executable and starts with first_part
                        if entry
                            .metadata()
                            .map(|m| m.permissions().mode() & 0o100 != 0) // user-executable
                            .unwrap_or(false)
                            && file_name_str.starts_with(first_part)
                        {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lcp_simple() {
        let names = vec![
            "xyz_foo".to_string(),
            "xyz_foo_bar".to_string(),
            "xyz_foo_bar_baz".to_string(),
        ];
        let names_ref: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
        assert_eq!(longest_common_prefix(&names_ref), "xyz_foo");
    }

    #[test]
    fn test_lcp_no_common() {
        let names = vec!["alpha".to_string(), "beta".to_string()];
        let names_ref: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
        assert_eq!(longest_common_prefix(&names_ref), "");
    }

    #[test]
    fn test_get_completions_dedup_echo() {
        // `echo` is a builtin; ensure it appears at most once in completions for "ech"
        let comps = get_completions("ech");
        let count = comps.iter().filter(|s| s.trim_end() == "echo").count();
        assert_eq!(count, 1);
    }
}
