use std::fs;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn check_ek(source: &str) -> (bool, String) {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);

    let path = format!(
        "tests/parser_error_{}_{}.ek",
        std::process::id(),
        id
    );

    
    fs::write(&path, source).expect("Cannot create test file");

    let output = Command::new(env!("CARGO_BIN_EXE_ek"))
        .args(["check", &path])
        .output()
        .expect("Failed to execute EK");

    let _ = fs::remove_file(&path);

    let error = String::from_utf8_lossy(&output.stderr).to_string();

    (output.status.success(), error)
}

#[test]
fn test_unclosed_block() {
    let (success, _) = check_ek(
        "if true {\n    print(\"Hello\")"
    );

    assert!(!success);
}

#[test]
fn test_duplicate_function_parameters() {
    let (success, error) = check_ek(
        "fn add(a, a) {\n    return a\n}"
    );

    assert!(!success);
    assert!(error.contains("Duplicate"));
}

#[test]
fn test_invalid_expression() {
    let (success, _) = check_ek(
        "let result = 10 +"
    );

    assert!(!success);
}

#[test]
fn test_unterminated_string() {
    let (success, error) = check_ek(
        "print(\"Hello)"
    );

    assert!(!success);
    assert!(error.to_lowercase().contains("string"));
}

#[test]
fn test_invalid_character() {
    let (success, _) = check_ek(
        "print(@)"
    );

    assert!(!success);
}
