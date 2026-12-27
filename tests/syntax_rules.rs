use std::{fs, process::Command};

fn run_ek(name: &str, source: &str) -> (bool, String, String) {
    let path = std::env::temp_dir().join(format!("ek_syntax_{}_{name}.ek", std::process::id()));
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

#[test]
fn keywords_cannot_be_used_as_names() {
    let sources = [
        "let print = 1",
        "var if = 1",
        "let true = 1",
        "fn while() {}",
        "fn f(in) {}",
        "for null in [1] {}",
        "print else",
    ];

    for (number, source) in sources.iter().enumerate() {
        let (success, _, stderr) = run_ek(&format!("keyword{number}"), source);

        assert!(!success, "{source}");
        assert!(
            stderr.contains("is a reserved keyword"),
            "{source}: {stderr}"
        );
    }
}

#[test]
fn expressions_continue_inside_parentheses_and_brackets() {
    let source = "fn add(a, b) { return a + b }\nlet v = [\n  1, // un\n  2,\n]\nprint add(\n  v[0],\n  v[1]\n)\nprint (1 +\n 2) * 3";
    let (success, stdout, stderr) = run_ek("multiline", source);

    assert!(success, "{stderr}");
    assert_eq!(stdout, "3\n9\n");
}

#[test]
fn line_numbers_stay_correct_after_a_multiline_expression() {
    let (success, _, stderr) = run_ek("lines", "let a = [\n1,\n2\n]\nprint b");

    assert!(!success);
    assert!(
        stderr.contains("Line 5, column 7: Unknown variable: b"),
        "{stderr}"
    );
}
