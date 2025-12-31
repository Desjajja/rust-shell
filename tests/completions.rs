use codecrafters_shell::completions::{get_completions, longest_common_prefix};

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