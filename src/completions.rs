use crate::builtins::BUILTINS;

pub fn get_completions(input: &str) -> Vec<String> {
    let mut parts = input.trim().split_whitespace();
    let first_part = parts.next().unwrap_or("");
    let args: Vec<&str> = parts.collect();

    let mut completions = Vec::new();

    if args.is_empty() {
        // Complete command names
        for &cmd in BUILTINS {
            if cmd.starts_with(first_part) {
                completions.push(cmd.to_string() + " "); // add space after command
            }
        }
        if let Ok(path_var) = std::env::var("PATH") {
            for dir in std::env::split_paths(&path_var) {
                if let Ok(entries) = std::fs::read_dir(dir) {
                    for entry in entries.flatten() {
                        let file_name = entry.file_name();
                        let file_name_str = file_name.to_string_lossy();
                        if file_name_str.starts_with(first_part) {
                            completions.push(file_name_str.to_string());
                        }
                    }
                }
            }
        }
    } else {
        // Future enhancement: complete arguments based on the command
    }

    completions
}