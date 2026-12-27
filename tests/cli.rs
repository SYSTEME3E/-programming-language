use std::process::Command;

fn ek_command() -> Command {
    Command::new(env!("CARGO_BIN_EXE_ek"))
}

#[test]
fn test_version_command() {
    let output = ek_command()
        .arg("version")
        .output()
        .expect("Failed to execute EK");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(stdout.contains("EK Programming Language 0.4.0"));
}

#[test]
fn test_help_command() {
    let output = ek_command()
        .arg("help")
        .output()
        .expect("Failed to execute EK");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(stdout.contains("Usage:"));
    assert!(stdout.contains("run"));
    assert!(stdout.contains("check"));
    assert!(stdout.contains("version"));
}


#[test]
fn test_run_example() {
    let output = ek_command()
        .args(["run", "examples/ek03_test.ek"])
        .output()
        .expect("Failed to execute EK");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);

    let expected = "1\n2\n3\n10\n5\n50\n15\n50\n";

    assert_eq!(stdout, expected);
}

#[test]
fn test_check_example() {
    let output = ek_command()
        .args(["check", "examples/ek03_test.ek"])
        .output()
        .expect("Failed to execute EK");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(stdout.contains("No syntax errors found."));
}

#[test]
fn test_unknown_command() {
    let output = ek_command()
        .arg("unknown")
        .output()
        .expect("Failed to execute EK");

    assert!(!output.status.success());

    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(stderr.contains("unknown command"));
}
