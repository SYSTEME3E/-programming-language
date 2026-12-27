use std::fs;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn run_ek(source: &str) -> (bool, String, String) {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);

    let path = format!(
        "tests/strings_{}_{}.ek",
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
fn test_string_variable() {
    let (success, stdout, stderr) =
        run_ek("let name = \"EK\"\nprint(name)");

    assert!(success, "{}", stderr);
    assert_eq!(stdout.trim(), "EK");
}

#[test]
fn test_string_concatenation() {
    let (success, stdout, stderr) =
        run_ek("let first = \"Hello \"\nlet second = \"World\"\nprint(first + second)");

    assert!(success, "{}", stderr);
    assert_eq!(stdout.trim(), "Hello World");
}

#[test]
fn test_string_indexing() {
    let (success, stdout, stderr) =
        run_ek("let word = \"EK\"\nprint(word[0])");

    assert!(success, "{}", stderr);
    assert_eq!(stdout.trim(), "E");
}

#[test]
fn test_string_comparison() {
    let (success, stdout, stderr) =
        run_ek("print(\"EK\" == \"EK\")\nprint(\"EK\" != \"Rust\")");

    assert!(success, "{}", stderr);
    assert_eq!(stdout, "true\ntrue\n");
}

#[test]
fn test_string_in_for_loop() {
    let (success, stdout, stderr) =
        run_ek("for letter in \"EK\" {\nprint(letter)\n}");

    assert!(success, "{}", stderr);
    assert_eq!(stdout, "E\nK\n");
}

#[test]
fn test_empty_string() {
    let (success, stdout, stderr) =
        run_ek("let text = \"\"\nprint(text)");

    assert!(success, "{}", stderr);
    assert_eq!(stdout, "\n");
}
