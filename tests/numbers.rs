use std::{fs, process::Command};

#[test]
fn numbers_are_displayed_correctly() {
    let source = "print 100000000000000000000\nprint -100000000000000000000\nprint 3.0\nprint 2.5\nprint -0\nprint [10, 0.1]";
    let path = std::env::temp_dir().join(format!("ek_numbers_{}.ek", std::process::id()));
    fs::write(&path, source).expect("Failed to write test file");

    let output = Command::new(env!("CARGO_BIN_EXE_ek"))
        .arg("run")
        .arg(&path)
        .output()
        .expect("Failed to execute EK");

    let _ = fs::remove_file(&path);

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "100000000000000000000\n-100000000000000000000\n3\n2.5\n0\n[10, 0.1]\n"
    );
}
