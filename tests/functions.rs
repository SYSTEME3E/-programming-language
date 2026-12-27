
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
    let source = r#"
fn greet() {
    print("Hello EK")
}
greet()
"#;

    let (success, stdout, stderr) = run_ek(source);

    assert!(success, "{}", stderr);
    assert!(stdout.contains("Hello EK"));
}

#[test]
fn test_function_with_parameters() {
    let source = r#"
fn add(a, b) {
    return a + b
}
print(add(10, 20))
"#;

    let (success, stdout, stderr) = run_ek(source);

    assert!(success, "{}", stderr);
    assert!(stdout.contains("30"));
}

#[test]
fn test_recursive_function() {
    let source = r#"
fn factorial(n) {
    if n <= 1 {
        return 1
    }

    return n * factorial(n - 1)
}

print(factorial(5))
"#;

    let (success, stdout, stderr) = run_ek(source);

    assert!(success, "{}", stderr);
    assert_eq!(stdout.trim(), "120");
}

#[test]
fn test_unknown_function() {
    let source = r#"
unknown_function()
"#;

    let (success, _, _) = run_ek(source);

    assert!(!success);
}

#[test]
fn test_function_wrong_argument_count() {
    let source = r#"
fn add(a, b) {
    return a + b
}

add(10)
"#;

    let (success, _, _) = run_ek(source);

    assert!(!success);
}
