use std::{fs, process::Command};

fn assert_error(command: &str, name: &str, source: &str, expected: &str) {
    let path = std::env::temp_dir().join(format!("ek_file_{}_{name}.ek", std::process::id()));
    fs::write(&path, source).expect("Failed to write test file");

    let output = Command::new(env!("CARGO_BIN_EXE_ek"))
        .arg(command)
        .arg(&path)
        .output()
        .expect("Failed to execute EK");

    let _ = fs::remove_file(&path);

    let stderr = String::from_utf8_lossy(&output.stderr);
    let expected = format!("EK error: {}: {expected}", path.display());

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stderr.trim_end(), expected);
}

#[test]
fn lexer_error_names_the_file() {
    assert_error(
        "check",
        "lexer",
        "let x = @",
        "Lexer error: Line 1, column 9: unexpected character '@'",
    );
}

#[test]
fn syntax_error_names_the_file() {
    assert_error(
        "check",
        "syntax",
        "let = 5",
        "Syntax error: Line 1, column 5: Expected an identifier",
    );
}

#[test]
fn runtime_error_names_the_file() {
    assert_error(
        "run",
        "runtime",
        "let a = 1\nprint b",
        "Runtime error: Line 2, column 7: Unknown variable: b",
    );
}
