use std::{fs, process::Command};

fn exit_code(args: &[&str]) -> Option<i32> {
    Command::new(env!("CARGO_BIN_EXE_ek"))
        .args(args)
        .output()
        .expect("Failed to execute EK")
        .status
        .code()
}

fn exit_code_for(command: &str, name: &str, source: &str) -> Option<i32> {
    let path = std::env::temp_dir().join(format!("ek_exit_{}_{name}.ek", std::process::id()));
    fs::write(&path, source).expect("Failed to write test file");

    let code = exit_code(&[command, path.to_str().expect("Invalid path")]);

    let _ = fs::remove_file(&path);
    code
}

#[test]
fn success_is_zero() {
    assert_eq!(exit_code_for("run", "ok", "print 1"), Some(0));
}

#[test]
fn runtime_error_is_one() {
    assert_eq!(exit_code_for("run", "runtime", "print x"), Some(1));
}

#[test]
fn incorrect_usage_is_two() {
    assert_eq!(exit_code(&[]), Some(2));
    assert_eq!(exit_code(&["unknown"]), Some(2));
    assert_eq!(exit_code(&["run", "file.txt"]), Some(2));
}

#[test]
fn unreadable_file_is_three() {
    assert_eq!(exit_code(&["run", "does_not_exist.ek"]), Some(3));
}

#[test]
fn lexer_and_syntax_errors_are_four() {
    assert_eq!(exit_code_for("check", "lexer", "@"), Some(4));
    assert_eq!(exit_code_for("check", "syntax", "let = 1"), Some(4));
}

#[test]
fn check_does_not_execute_the_program() {
    assert_eq!(exit_code_for("check", "no_run", "print unknown"), Some(0));
}
