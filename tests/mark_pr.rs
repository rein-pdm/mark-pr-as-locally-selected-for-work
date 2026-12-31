//! Tests of `mark-pr-as-locally-selected-for-work`: the pick file path it prints.
#![cfg(unix)]

use std::{env, ffi::OsStr, fs, os::unix::ffi::OsStrExt, path::Path, process::Command};

const BIN: &str = env!("CARGO_BIN_EXE_mark-pr-as-locally-selected-for-work");
const USAGE: &str =
    "usage: mark-pr-as-locally-selected-for-work [--run <id>] <owner|owner/repo>...";

#[test]
fn no_arguments_is_a_usage_error() {
    let out = Command::new(BIN).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}

/// Run the tool with a state folder and return the pick file name it prints.
fn pick_file_name(args: &[&str]) -> String {
    // One folder per test thread: tests run in parallel and each removes its own folder.
    let dir = env::temp_dir().join(format!(
        "mark-pr-run-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let out = Command::new(BIN)
        .args(args)
        .env("REIN_PROJECT_CLEANUP_STATE", &dir)
        .output()
        .unwrap();
    if let Err(e) = fs::remove_dir_all(&dir) {
        eprintln!("{}: {e}", dir.display());
    }
    assert!(out.status.success(), "{args:?}");
    let printed = String::from_utf8(out.stdout).unwrap();
    Path::new(printed.trim_end())
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .to_string()
}

/// Assert that the tool rejects these arguments: exit 2, a reason line, then usage on stderr, nothing on stdout.
fn assert_usage_error(args: &[&str]) {
    let out = Command::new(BIN).args(args).output().unwrap();
    assert_usage_failure(&out, &format!("{args:?}"));
}

/// Assert that a finished run exited 2 with a reason line followed by the usage line on stderr.
fn assert_usage_failure(out: &std::process::Output, what: &str) {
    assert_eq!(out.status.code(), Some(2), "{what}");
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    let lines: Vec<&str> = err.lines().collect();
    assert_eq!(lines.len(), 2, "{what}: {err}");
    assert!(
        lines[0].starts_with("mark-pr-as-locally-selected-for-work: "),
        "{what}: {err}"
    );
    assert_eq!(lines[1], USAGE, "{what}");
    assert!(out.stdout.is_empty(), "{what}");
}

// Literal values come from `printf 'run x\ntupe12334\n' | cksum` and `printf 'run a\nb\ntupe12334\n' | cksum`.
#[test]
fn run_id_gives_its_own_pick_file() {
    assert_eq!(
        pick_file_name(&["--run", "x", "tupe12334"]),
        "pick-2234895685.json"
    );
    assert_eq!(
        pick_file_name(&["--run", "a", "b", "tupe12334"]),
        "pick-1637367365.json"
    );
}

#[test]
fn two_run_ids_give_two_pick_files() {
    assert_ne!(
        pick_file_name(&["--run", "x", "tupe12334"]),
        pick_file_name(&["--run", "y", "tupe12334"])
    );
}

#[test]
fn same_run_id_with_targets_in_another_order_gives_one_pick_file() {
    assert_eq!(
        pick_file_name(&["--run", "a", "tupe12334", "b"]),
        pick_file_name(&["--run", "a", "b", "tupe12334"])
    );
}

#[test]
fn duplicate_targets_give_the_same_pick_file_with_run_id() {
    assert_eq!(
        pick_file_name(&["--run", "a", "tupe12334", "tupe12334"]),
        pick_file_name(&["--run", "a", "tupe12334"])
    );
    assert_eq!(
        pick_file_name(&["--run", "a", "b", "tupe12334", "b"]),
        pick_file_name(&["--run", "a", "b", "tupe12334"])
    );
}

#[test]
fn non_utf8_argument_is_a_usage_error_not_a_panic() {
    let out = Command::new(BIN)
        .arg(OsStr::from_bytes(b"tupe\xff"))
        .output()
        .unwrap();
    assert_usage_failure(&out, "non-UTF-8 target");
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(err.contains("not valid UTF-8"), "{err}");
}

#[test]
fn rejects_bad_run_arguments_with_usage_on_stderr() {
    assert_usage_error(&["--run"]);
    assert_usage_error(&["--run", "x"]);
    assert_usage_error(&["--", "tupe12334"]);
    assert_usage_error(&["--foo", "tupe12334"]);
    assert_usage_error(&["--run=x", "tupe12334"]);
    assert_usage_error(&["--run", "a", "--run", "b", "tupe12334"]);
    assert_usage_error(&["tupe12334", "--run", "x"]);
    assert_usage_error(&["--run", "", "tupe12334"]);
    assert_usage_error(&["--run", "-x", "tupe12334"]);
    assert_usage_error(&["--run", "a\nb", "tupe12334"]);
    assert_usage_error(&["--run", "a b", "tupe12334"]);
    assert_usage_error(&["--run", "a\tb", "tupe12334"]);
}

#[test]
fn rejects_bad_targets_with_usage_on_stderr() {
    assert_usage_error(&["--run", "x", ""]);
    assert_usage_error(&["--run", "x", "tupe 12334"]);
    assert_usage_error(&["--run", "x", "tupe\t12334"]);
    assert_usage_error(&["tupe 12334"]);
}

#[test]
fn usage_error_names_the_reason_before_the_usage_line() {
    let out = Command::new(BIN)
        .args(["--run", "x", "tupe 12334"])
        .output()
        .unwrap();
    assert_usage_failure(&out, "whitespace in target");
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(err.contains("invalid target"), "{err}");
}

#[test]
fn prints_the_pick_file_path_in_the_state_folder() {
    let dir = env::temp_dir().join(format!("mark-pr-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let out = Command::new(BIN)
        .arg("tupe12334")
        .env("REIN_PROJECT_CLEANUP_STATE", &dir)
        .output()
        .unwrap();
    assert!(out.status.success());
    let printed = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        printed.trim_end(),
        dir.join("pick-547327487.json").to_str().unwrap()
    );
    assert!(dir.is_dir(), "the state folder is created");
    fs::remove_dir_all(&dir).unwrap();
}
