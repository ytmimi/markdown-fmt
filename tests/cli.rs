#![cfg(feature = "build-binary")]
//! Integration tests for the Markdown formatter CLI.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn fixture(name: &str, input: &str) -> (PathBuf, Command) {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.md"));
    fs::write(&path, input).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_markdown-fmt"));
    command.env_remove("MARKDOWN_FMT_LOG").arg(&path);
    (path, command)
}

#[test]
fn debug_logs_go_to_stderr() {
    let (path, mut command) = fixture("debug", "#   title\n");
    let output = command
        .env("MARKDOWN_FMT_LOG", "debug")
        .arg("--stdout")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout, b"# title\n");
    assert!(!output.stderr.is_empty());
    assert_eq!(fs::read(path).unwrap(), b"#   title\n");
}
