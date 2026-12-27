use std::fs;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn run_ek(source: &str) -> (bool, String, String) {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);

    let path = format!(
        "tests/arrays_{}_{}.ek",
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
fn test_array_creation() {
    let (success, stdout, stderr) =
        run_ek("let numbers = [10, 20, 30]\nprint(numbers[0])");

    assert!(success, "{}", stderr);
    assert!(stdout.contains("10"));
}

#[test]
fn test_array_modification() {
    let (success, stdout, stderr) =
        run_ek("var numbers = [10, 20, 30]\nnumbers[1] = 50\nprint(numbers[1])");

    assert!(success, "{}", stderr);
    assert!(stdout.contains("50"));
}

#[test]
fn test_array_loop() {
    let (success, stdout, stderr) =
        run_ek("let numbers = [1, 2, 3]\nfor item in numbers {\nprint(item)\n}");

    assert!(success, "{}", stderr);
    assert_eq!(stdout, "1\n2\n3\n");
}

#[test]
fn test_empty_array() {
    let (success, _, stderr) =
        run_ek("let numbers = []");

    assert!(success, "{}", stderr);
}

#[test]
fn test_nested_array() {
    let (success, stdout, stderr) =
        run_ek("let matrix = [[1, 2], [3, 4]]\nprint(matrix[1][0])");

    assert!(success, "{}", stderr);
    assert!(stdout.contains("3"));
}

#[test]
fn test_array_out_of_bounds() {
    let (success, _, stderr) =
        run_ek("let numbers = [1, 2]\nprint(numbers[5])");

    assert!(!success);
    assert!(stderr.contains("Array index out of bounds"));
}
