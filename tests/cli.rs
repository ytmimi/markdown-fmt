#![cfg(feature = "build-binary")]
//! Integration tests for the Markdown formatter CLI.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::SystemTime;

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

#[test]
fn idempotent_formats_in_place_after_success() {
    let (path, mut command) = fixture("stable", "#   title\n");
    let output = command.arg("--idempotent").output().unwrap();
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(fs::read(path).unwrap(), b"# title\n");
}

#[test]
fn idempotent_rejects_unstable_output_before_writing() {
    // Wrapping exposes a heading whose spacing changes on the second pass.
    let input = "hello world #   title\n";
    let (path, mut command) = fixture("unstable", input);
    command.args(["--idempotent", "--max-width", "11"]);
    for stdout in [false, true] {
        if stdout {
            command.arg("--stdout");
        }
        let output = command.output().unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("not idempotent"));
        assert!(output.stdout.is_empty());
        assert_eq!(fs::read_to_string(&path).unwrap(), input);
    }
}

#[test]
fn unchanged_input_preserves_modification_time() {
    let (path, mut command) = fixture("unchanged", "hello\n");
    fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(SystemTime::UNIX_EPOCH)
        .unwrap();
    assert!(command.status().unwrap().success());
    assert_eq!(
        fs::metadata(path).unwrap().modified().unwrap(),
        SystemTime::UNIX_EPOCH
    );
}
