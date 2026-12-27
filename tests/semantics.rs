
use std::fs;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn run_ek(source: &str) -> (bool, String) {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);

    let path = format!(
        "tests/temp_{}_{}.ek",
        std::process::id(),
        id
    );

    fs::write(&path, source).expect("Cannot create test file");

    let output = Command::new(env!("CARGO_BIN_EXE_ek"))
        .args(["run", &path])
        .output()
        .expect("Failed to execute EK");

    let _ = fs::remove_file(&path);

    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    (output.status.success(), stderr)
}


#[test]
fn test_immutable_variable() {
    let (success, error) = run_ek(
        "let age = 20\nage = 30"
    );

    assert!(!success);
    assert!(error.contains("Cannot modify immutable variable"));
}

#[test]
fn test_duplicate_variable() {
    let (success, error) = run_ek(
        "let age = 20\nlet age = 30"
    );

    assert!(!success);
    assert!(error.contains("Variable already declared"));
}

#[test]
fn test_unknown_variable() {
    let (success, error) = run_ek(
        "print(unknown)"
    );

    assert!(!success);
    assert!(error.contains("Unknown variable"));
}

#[test]
fn test_array_out_of_bounds() {
    let (success, error) = run_ek(
        "let numbers = [10, 20]\nprint(numbers[5])"
    );

    assert!(!success);
    assert!(error.contains("Array index out of bounds"));
}

#[test]
fn test_function_execution() {
    let (success, error) = run_ek(
        "fn multiply(a, b) {\nreturn a * b\n}\nprint(multiply(5, 4))"
    );

    assert!(success, "{}", error);
}
