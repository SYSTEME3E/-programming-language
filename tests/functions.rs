use std::fs;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn run_ek(source: &str) -> (bool, String, String) {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);

    let path = format!(
        "tests/functions_{}_{}.ek",
        std::process::id(),
        id
    );

    fs::write(&path, source).expect("Cannot create test file");

    let output = Command::new(env!("CARGO_BIN_EXE_ek"))
        .args(["run", &path])
        .output()
        .expect("Failed to execute EK");

    let _ = fs::remove_file(&path);

    (
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    )
}

#[test]
fn test_simple_function() {
    let (success, stdout, stderr) = run_ek(
        "fn greet() {\n    print(\"Hello EK\")\n}\ngreet()"
    );

    assert!(success, "{}", stderr);
    assert!(stdout.contains("Hello EK"));
}

#[test]
fn test_function_with_parameters() {
    let (success, stdout, stderr) = run_ek(
        "fn add(a, b) {\n    return a + b\n}\nprint(add(10, 20))"
    );

    assert!(success, "{}", stderr);
    assert!(stdout.contains("30"));
}

#[test]
fn test_recursive_function() {
    let (success, stdout, stderr) = run_ek(
        "fn factorial(n) {\n\
            if n <= 1 {\n\
                return 1\n\
            }\n\
            return n * factorial(n - 1)\n\
        }\n\
        print(factorial(5))"
    );

    assert!(success, "{}", stderr);
    assert!(stdout.contains("120"));
}

#[test]
fn test_unknown_function() {
    let (success, _, _) = run_ek(
        "unknown_function()"
    );

    assert!(!success);
}

#[test]
fn test_function_wrong_argument_count() {
    let (success, _, _) = run_ek(
        "fn add(a, b) {\n    return a + b\n}\nadd(10)"
    );

    assert!(!success);
}