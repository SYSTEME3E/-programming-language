use std::{fs, path::Path, process::Command};

#[test]
fn every_example_runs() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    let mut count = 0;

    for entry in fs::read_dir(directory).expect("Missing examples directory") {
        let path = entry.expect("Unreadable entry").path();

        if path.extension().is_none_or(|extension| extension != "ek") {
            continue;
        }

        let output = Command::new(env!("CARGO_BIN_EXE_ek"))
            .arg("run")
            .arg(&path)
            .output()
            .expect("Failed to execute EK");

        assert!(
            output.status.success(),
            "{}: {}",
            path.display(),
            String::from_utf8_lossy(&output.stderr)
        );

        count += 1;
    }

    assert!(count > 0, "no example found");
}
