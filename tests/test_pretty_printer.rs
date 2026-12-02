use bat::PrettyPrinter;

/// Header wrapping used to call `split_at(0)` when the terminal was zero
/// columns wide, which never consumed a grapheme and printed empty header
/// lines forever. `--terminal-width=0` is rejected on the CLI (#535, #559);
/// a detected width of 0 and `PrettyPrinter::term_width(0)` still reach this path.
#[test]
fn header_does_not_loop_when_terminal_width_is_zero() {
    let mut output = String::new();
    PrettyPrinter::new()
        .term_width(0)
        .colored_output(false)
        .header(true)
        .grid(false)
        .line_numbers(false)
        .input_from_bytes(b"hi\n")
        .print_with_writer(Some(&mut output))
        .expect("printing at width 0 should finish");

    assert!(
        output.contains("READER"),
        "header should be printed, got {output:?}"
    );
    assert!(
        output.contains("hi"),
        "file contents should be printed, got {output:?}"
    );
    assert!(
        output.len() < 200,
        "output should stay bounded, got {} bytes: {output:?}",
        output.len()
    );
}

#[test]
fn syntaxes() {
    let printer = PrettyPrinter::new();
    let syntaxes: Vec<String> = printer.syntaxes().map(|s| s.name).collect();

    // Just do some sanity checking
    assert!(syntaxes.contains(&"Rust".to_string()));
    assert!(syntaxes.contains(&"Java".to_string()));
    assert!(!syntaxes.contains(&"this-language-does-not-exist".to_string()));

    // This language exists but is hidden, so we should not see it; it shall
    // have been filtered out before getting to us
    assert!(!syntaxes.contains(&"Git Common".to_string()));
}
