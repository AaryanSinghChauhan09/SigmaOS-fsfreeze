// SPDX-License-Identifier: GPL-3.0-or-later
//! CLI integration tests for sigmaos-fsfreeze.

use std::process::{Command, Output};

fn bin() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_sigmaos-fsfreeze"));
    c.env_clear().env("PATH", "/usr/bin:/bin");
    c
}

fn run(args: &[&str]) -> Output {
    bin().args(args).output().expect("spawn fsfreeze")
}

#[test]
fn no_action_fails() {
    let out = run(&[]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("neither --freeze or --unfreeze specified")
    );
}

#[test]
fn freeze_no_file_fails() {
    let out = run(&["-f"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("no filename specified"));
}

#[test]
fn extra_operands_fail() {
    let out = run(&["-f", "/tmp", "extra"]);
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("unexpected number of arguments"));
    assert!(err.contains("--help' for more information"));
}

#[test]
fn mutually_exclusive() {
    for args in [
        vec!["-f", "-u", "/"],
        vec!["-u", "-f", "/"],
        vec!["-fu", "/"],
        vec!["--freeze", "--unfreeze", "/"],
    ] {
        let out = run(&args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        assert!(
            String::from_utf8_lossy(&out.stderr)
                .contains("mutually exclusive arguments: --freeze --unfreeze"),
            "{args:?}"
        );
    }
}

#[test]
fn repeated_same_action_ok() {
    // -f -f is not a conflict; fails later at ioctl/open stage
    let out = run(&["-f", "-f", "/etc/hostname"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("is not a directory"));
}

#[test]
fn non_directory_rejected() {
    let out = run(&["-f", "/etc/hostname"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("is not a directory"));
}

#[test]
fn nonexistent_path() {
    let out = run(&["-f", "/nonexistent-xyz"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("cannot open"));
}

#[test]
fn help_and_version() {
    for flag in ["--help", "-h", "--version", "-V"] {
        assert!(run(&[flag]).status.success(), "{flag}");
    }
}

#[test]
fn option_after_operand_permuted() {
    // "/ -f" permutes to -f / -> ioctl EPERM or is-dir pass
    let out = run(&["/etc/hostname", "-f"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("is not a directory"));
}
