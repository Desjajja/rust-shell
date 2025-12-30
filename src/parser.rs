pub fn parse_line(line: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_single_quote = false;
    let mut in_double_quote = false;
    let mut after_backslash = false;
    let mut chars = line.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '\\' if !after_backslash && is_char_special(*chars.peek().unwrap_or(&' ')) => {
                after_backslash = true
            }
            '\'' if !(in_double_quote || after_backslash) => in_single_quote = !in_single_quote,
            '\"' if !(in_single_quote || after_backslash) => in_double_quote = !in_double_quote,
            ' ' | '\t' if !(in_single_quote || in_double_quote || after_backslash) => {
                if !current.is_empty() {
                    tokens.push(current);
                }
                current = String::new();
            }
            _ => {
                current.push(ch);
                after_backslash = false;
            }
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }

    tokens
}

fn is_char_special(c: char) -> bool {
    matches!(c, '$' | '`' | '"' | '\\' | '\n' | ' ' | '\'')
}
