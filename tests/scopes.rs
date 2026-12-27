use std::{fs, process::Command};

fn run_ek(name: &str, source: &str) -> (bool, String, String) {
    let path = std::env::temp_dir().join(format!("ek_scope_{}_{name}.ek", std::process::id()));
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
fn function_ignores_the_callers_locals() {
    let source = "let x = 1\nfn f() { return x }\nfn g() {\n let x = 2\n return f()\n}\nprint g()";
    let (success, stdout, stderr) = run_ek("lexical", source);

    assert!(success, "{stderr}");
    assert_eq!(stdout, "1\n");
}

#[test]
fn callers_local_is_unknown_inside_a_function() {
    let source = "fn f() { return secret }\nif true {\n let secret = 2\n print f()\n}";
    let (success, _, stderr) = run_ek("hidden", source);

    assert!(!success);
    assert!(stderr.contains("Unknown variable: secret"), "{stderr}");
}

#[test]
fn caller_scope_is_restored_after_a_call() {
    let source = "var total = 0\nfn add(n) { total = total + n }\nfor i in [1, 2] {\n let k = i\n add(k)\n print k\n}\nprint total";
    let (success, stdout, stderr) = run_ek("restore", source);

    assert!(success, "{stderr}");
    assert_eq!(stdout, "1\n2\n3\n");
}

#[test]
fn bounded_recursion_works() {
    let source = "fn sum(n) {\n if n == 0 { return 0 }\n return n + sum(n - 1)\n}\nprint sum(900)";
    let (success, stdout, stderr) = run_ek("sum", source);

    assert!(success, "{stderr}");
    assert_eq!(stdout, "405450\n");
}

#[test]
fn infinite_recursion_is_an_error_not_a_crash() {
    let source = "fn f(n) { return f(n + 1) }\nf(0)";
    let (success, _, stderr) = run_ek("infinite", source);

    assert!(!success);
    assert!(stderr.contains("Recursion limit exceeded"), "{stderr}");
}
