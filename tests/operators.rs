use std::fs;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn run_ek(source: &str) -> (bool, String, String) {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);

    let path = format!(
        "tests/operators_{}_{}.ek",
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
fn test_addition() {
    let (success, stdout, stderr) = run_ek("print(10 + 5)");

    assert!(success, "{}", stderr);
    assert_eq!(stdout.trim(), "15");
}

#[test]
fn test_subtraction() {
    let (success, stdout, stderr) = run_ek("print(20 - 8)");

    assert!(success, "{}", stderr);
    assert_eq!(stdout.trim(), "12");
}

#[test]
fn test_multiplication() {
    let (success, stdout, stderr) = run_ek("print(6 * 7)");

    assert!(success, "{}", stderr);
    assert_eq!(stdout.trim(), "42");
}

#[test]
fn test_division() {
    let (success, stdout, stderr) = run_ek("print(20 / 4)");

    assert!(success, "{}", stderr);
    assert_eq!(stdout.trim(), "5");
}

#[test]
fn test_comparison_operators() {
    let source = "
print(10 > 5)
print(10 < 5)
print(10 >= 10)
print(5 <= 10)
print(10 == 10)
print(10 != 5)
";

    let (success, stdout, stderr) = run_ek(source);

    assert!(success, "{}", stderr);
    assert_eq!(
        stdout,
        "true\nfalse\ntrue\ntrue\ntrue\ntrue\n"
    );
}

#[test]
fn test_logical_and() {
    let (success, stdout, stderr) =
        run_ek("print(true && true)\nprint(true && false)");

    assert!(success, "{}", stderr);
    assert_eq!(stdout, "true\nfalse\n");
}

#[test]
fn test_logical_or() {
    let (success, stdout, stderr) =
        run_ek("print(false || true)\nprint(false || false)");

    assert!(success, "{}", stderr);
    assert_eq!(stdout, "true\nfalse\n");
}

#[test]
fn test_logical_not() {
    let (success, stdout, stderr) =
        run_ek("print(!true)\nprint(!false)");

    assert!(success, "{}", stderr);
    assert_eq!(stdout, "false\ntrue\n");
}

#[test]
fn test_string_concatenation() {
    let (success, stdout, stderr) =
        run_ek("print(\"Hello \" + \"EK\")");

    assert!(success, "{}", stderr);
    assert_eq!(stdout.trim(), "Hello EK");
}
