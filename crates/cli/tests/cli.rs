//! ビルドしたバイナリを実際に起動して、終了コードと出力を確かめる。

use std::process::Command;

fn myapp() -> Command {
    Command::new(env!("CARGO_BIN_EXE_myapp"))
}

#[test]
fn hello_succeeds() {
    let output = myapp().args(["hello", "Ferris"]).output().unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout), "Hello, Ferris!\n");
}

#[test]
fn error_exits_with_non_zero_and_writes_to_stderr() {
    let output = myapp().args(["hello", ""]).output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert!(String::from_utf8_lossy(&output.stderr).contains("name must not be empty"));
}

#[test]
fn version_matches_package_version() {
    let output = myapp().arg("--version").output().unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        format!("myapp {}", env!("CARGO_PKG_VERSION"))
    );
}
