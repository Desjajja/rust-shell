pub fn parse_line(line: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_single_quote = false;
    let mut in_double_quote = false;
    let mut after_backslash = false;
    let mut chars = line.chars().peekable();

    while let Some(ch) = chars.next() {
        if after_backslash {
            // Handle escape: push interpreted char
            // Outside quotes/backslash-escape: backslash removes special meaning and leaves the next char as-is.
            let escaped = ch;
            current.push(escaped);
            after_backslash = false;
            continue;
        }

        match ch {
            '\\' if !in_single_quote => {
                if in_double_quote {
                    // In double quotes, backslash is only special before certain chars.
                    match chars.peek() {
                        Some(&next) if next == '"' || next == '\\' || next == '$' || next == '`' => {
                            after_backslash = true;
                        }
                        _ => {
                            // Preserve backslash as a literal when not escaping a special char.
                            current.push('\\');
                        }
                    }
                } else {
                    // Outside quotes: backslash escapes any next character (removed, next char taken literally).
                    after_backslash = true;
                }
            }
            '\'' if !in_double_quote => in_single_quote = !in_single_quote,
            '\"' if !in_single_quote => in_double_quote = !in_double_quote,
            ' ' | '\t' if !(in_single_quote || in_double_quote) => {
                if !current.is_empty() {
                    tokens.push(current);
                    current = String::new();
                }
            }
            _ => current.push(ch),
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }

    tokens
}
