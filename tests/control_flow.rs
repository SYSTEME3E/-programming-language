use std::fs;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn run_ek(source: &str) -> (bool, String, String) {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);

    let path = format!(
        "tests/control_flow_{}_{}.ek",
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
fn test_if_true() {
    let (success, stdout, stderr) =
        run_ek("if true {\nprint(\"YES\")\n}");

    assert!(success, "{}", stderr);
    assert_eq!(stdout.trim(), "YES");
}

#[test]
fn test_if_false_else() {
    let (success, stdout, stderr) =
        run_ek("if false {\nprint(\"YES\")\n} else {\nprint(\"NO\")\n}");

    assert!(success, "{}", stderr);
    assert_eq!(stdout.trim(), "NO");
}

#[test]
fn test_else_if() {
    let source = "
let number = 2

if number == 1 {
    print(\"ONE\")
} else if number == 2 {
    print(\"TWO\")
} else {
    print(\"OTHER\")
}
";

    let (success, stdout, stderr) = run_ek(source);

    assert!(success, "{}", stderr);
    assert_eq!(stdout.trim(), "TWO");
}

#[test]
fn test_while_loop() {
    let source = "
var count = 1

while count <= 3 {
    print(count)
    count = count + 1
}
";

    let (success, stdout, stderr) = run_ek(source);

    assert!(success, "{}", stderr);
    assert_eq!(stdout, "1\n2\n3\n");
}

#[test]
fn test_for_loop() {
    let source = "
for item in [10, 20, 30] {
    print(item)
}
";

    let (success, stdout, stderr) = run_ek(source);

    assert!(success, "{}", stderr);
    assert_eq!(stdout, "10\n20\n30\n");
}

#[test]
fn test_nested_loops() {
    let source = "
for a in [1, 2] {
    for b in [3, 4] {
        print(a + b)
    }
}
";

    let (success, stdout, stderr) = run_ek(source);

    assert!(success, "{}", stderr);
    assert_eq!(stdout, "4\n5\n5\n6\n");
}
