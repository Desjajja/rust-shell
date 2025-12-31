/// Parses a command line string into a vector of tokens, handling shell-like quoting and escaping.
///
/// This function tokenizes the input `line` by splitting on whitespace, while respecting single quotes (`'`),
/// double quotes (`"`), and backslash escapes (`\`). It supports:
/// - Single quotes: Treat the enclosed content literally, ignoring escapes.
/// - Double quotes: Allow certain escapes (e.g., `\"`, `\\`, `\$`, `\``, `\n`).
/// - Backslashes: Escape the next character outside quotes, or specific characters inside double quotes.
///
/// # Arguments
/// * `line` - A string slice representing the command line to parse.
///
/// # Returns
/// A `Vec<String>` containing the parsed tokens.
///
/// # Examples
/// ```
/// let tokens = codecrafters_shell::parser::parse_line("echo 'hello world'");
/// assert_eq!(tokens, vec!["echo", "hello world"]);
///
/// let tokens = codecrafters_shell::parser::parse_line("echo \"hello\\nworld\"");
/// assert_eq!(tokens, vec!["echo", "hello\nworld"]);
/// ```
pub fn parse_line(line: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_single_quote = false;
    let mut in_double_quote = false;
    let mut after_backslash = false;
    let mut chars = line.chars().peekable();

    while let Some(ch) = chars.next() {
        if after_backslash {
            handle_escape(&mut current, ch, in_single_quote, in_double_quote);
            after_backslash = false;
            continue;
        }

        match ch {
            '\\' => {
                after_backslash =
                    handle_backslash(&mut current, &mut chars, in_single_quote, in_double_quote);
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

fn handle_escape(current: &mut String, ch: char, in_single_quote: bool, in_double_quote: bool) {
    // In single quotes, escapes are literal (backslash + char). In double quotes, \n should become a newline.
    let escaped = if ch == 'n' {
        if in_single_quote {
            "\\n".to_string()
        } else if in_double_quote {
            "n".to_string()
            
        } else {
            "\n".to_string()
        }
    } else {
        ch.to_string()
    };
    current.push_str(&escaped);
}

fn handle_backslash(
    current: &mut String,
    chars: &mut std::iter::Peekable<std::str::Chars>,
    in_single_quote: bool,
    in_double_quote: bool,
) -> bool {
    if in_single_quote {
        current.push('\\');
        false
    } else if in_double_quote {
        match chars.peek() {
            Some(&next)
                if next == '"' || next == '\\' || next == '$' || next == '`' || next == 'n' =>
            {
                true
            }
            _ => {
                current.push('\\');
                false
            }
        }
    } else {
        true
    }
}
