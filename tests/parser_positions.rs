use std::{fs, process::Command};

fn run_ek(name: &str, source: &str) -> (bool, String, String) {
    let path = std::env::temp_dir().join(format!("ek_{}_{name}.ek", std::process::id()));
    fs::write(&path, source).expect("Failed to write test file");

    let output = Command::new(env!("CARGO_BIN_EXE_ek"))
        .arg("run")
        .arg(&path)
        .output()
        .expect("Failed to execute EK");

    let _ = fs::remove_file(&path);

    (
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

fn assert_error(name: &str, source: &str, expected: &str) {
    let (success, _, stderr) = run_ek(name, source);

    assert!(!success, "program should fail: {source}");
    assert!(
        stderr.contains(expected),
        "expected '{expected}', got: {stderr}"
    );
}

#[test]
fn unknown_variable_points_to_the_variable() {
    assert_error(
        "var",
        "let a = 1 + y",
        "Line 1, column 13: Unknown variable: y",
    );
}

#[test]
fn nested_operation_points_to_its_own_start() {
    assert_error(
        "div",
        "let a = 10\nlet b = a + a / 0",
        "Line 2, column 13: Division by zero",
    );
}

#[test]
fn missing_identifier_points_to_the_wrong_token() {
    assert_error(
        "ident",
        "let = 5",
        "Line 1, column 5: Expected an identifier",
    );
}

#[test]
fn parentheses_can_start_a_larger_expression() {
    let source = "print (1 + 2) * 3\nif (true) && (true) { print 1 }";
    let (success, stdout, stderr) = run_ek("paren", source);

    assert!(success, "{stderr}");
    assert_eq!(stdout, "9\n1\n");
}

#[test]
fn array_assignment_still_works() {
    let source = "var a = [1]\n(a)[0] = 2\nprint a[0]";
    let (success, stdout, stderr) = run_ek("assign", source);

    assert!(success, "{stderr}");
    assert_eq!(stdout, "2\n");
}

#[test]
fn deep_nesting_is_an_error_not_a_crash() {
    let source = format!("print {}1{}", "(".repeat(100_000), ")".repeat(100_000));

    assert_error("deep", &source, "nested too deeply");
}

#[test]
fn very_long_expression_is_an_error_not_a_crash() {
    let source = format!("print 1{}", " + 1".repeat(100_000));

    assert_error("long", &source, "Expression is too long");
}
