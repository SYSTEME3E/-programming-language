use std::process::Command;

fn ek_command() -> Command {
    Command::new(env!("CARGO_BIN_EXE_ek"))
}

#[test]
fn test_missing_arguments() {
    let output = ek_command()
        .output()
        .expect("Failed to execute EK");

    assert_eq!(output.status.code(), Some(2));

    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(stdout.contains("Usage:"));
}


#[test]
fn test_invalid_file_extension() {
    let output = ek_command()
        .args(["run", "examples/test.txt"])
        .output()
        .expect("Failed to execute EK");

    assert!(!output.status.success());

    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(stderr.contains(".ek extension"));
}

#[test]
fn test_missing_file() {
    let output = ek_command()
        .args(["run", "examples/file_that_does_not_exist.ek"])
        .output()
        .expect("Failed to execute EK");

    assert!(!output.status.success());

    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(stderr.contains("Cannot read"));
}

#[test]
fn test_unknown_command() {
    let output = ek_command()
        .arg("unknown")
        .output()
        .expect("Failed to execute EK");

    assert_eq!(output.status.code(), Some(2));

    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(stderr.contains("unknown command"));
}
