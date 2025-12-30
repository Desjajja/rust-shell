pub fn parse_line(line: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_single_quote = false;
    let mut in_double_quote = false;
    let mut chars = line.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '\'' if !in_double_quote => in_single_quote = !in_single_quote,
            '\"' if !in_single_quote => in_double_quote = !in_double_quote,
            ' ' | '\t' if !(in_single_quote || in_double_quote) => {
                if !current.is_empty() {
                    tokens.push(current);
                }
                current = String::new();
            }
            _ => current.push(ch),
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }

    tokens
}
