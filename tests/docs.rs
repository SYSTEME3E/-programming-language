use std::{fs, process::Command};

#[test]
fn every_example_in_the_language_guide_runs() {
    let guide = include_str!("../docs/language.md");
    let mut examples = Vec::new();
    let mut current: Option<String> = None;

    for line in guide.lines() {
        if line == "```ek" {
            current = Some(String::new());
        } else if line == "```" {
            if let Some(code) = current.take() {
                examples.push(code);
            }
        } else if let Some(code) = current.as_mut() {
            code.push_str(line);
            code.push('\n');
        }
    }

    assert!(!examples.is_empty(), "no example found");

    for (number, code) in examples.iter().enumerate() {
        let path = std::env::temp_dir().join(format!("ek_docs_{}_{number}.ek", std::process::id()));
        fs::write(&path, code).expect("Failed to write example");

        let output = Command::new(env!("CARGO_BIN_EXE_ek"))
            .arg("run")
            .arg(&path)
            .output()
            .expect("Failed to execute EK");

        let _ = fs::remove_file(&path);

        assert!(
            output.status.success(),
            "example {} failed:\n{code}\n{}",
            number + 1,
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
