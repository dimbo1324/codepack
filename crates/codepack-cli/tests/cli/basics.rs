//! Exit codes, the `--json` envelope, and the always-available commands (help,
//! version, completions, manpage).

use super::*;

#[test]
fn a_clean_project_exits_zero() {
    let sandbox = Sandbox::new();
    assert_eq!(
        code(&sandbox.run(&["scan", &sandbox.project().display().to_string()])),
        0
    );
}

#[test]
fn critical_secrets_exit_three() {
    let sandbox = Sandbox::new().with_secret();
    let output = sandbox.run(&["scan", &sandbox.project().display().to_string()]);
    assert_eq!(
        code(&output),
        3,
        "a .env with a credential must gate a pipeline.\nstdout:\n{}",
        stdout(&output)
    );
}

#[test]
fn a_missing_project_exits_one_not_three() {
    // The distinction matters: 3 means "scanned successfully, found secrets". A failed
    // run reporting 3 would tell a pipeline the result is trustworthy.
    let sandbox = Sandbox::new();
    let output = sandbox.run(&["scan", "definitely-not-a-directory-9f3b"]);
    assert_eq!(code(&output), 1);
    assert!(stderr(&output).contains("definitely-not-a-directory-9f3b"));
}

#[test]
fn unknown_arguments_exit_two() {
    let sandbox = Sandbox::new();
    assert_eq!(code(&sandbox.run(&["--not-a-flag"])), 2);
    assert_eq!(code(&sandbox.run(&["frobnicate"])), 2);
    assert_eq!(
        code(&sandbox.run(&["scan", ".", "--safe-mode", "paranoid"])),
        2
    );
}

#[test]
fn every_command_emits_a_versioned_envelope() {
    let sandbox = Sandbox::new();
    let project = sandbox.project().display().to_string();

    for (args, command) in [
        (vec!["--json", "preview", project.as_str()], "preview"),
        (vec!["--json", "scan", project.as_str()], "scan"),
        (vec!["--json", "history"], "history"),
        (vec!["--json", "doctor"], "doctor"),
        (
            vec!["--json", "explain", "src/main.py", project.as_str()],
            "explain",
        ),
        (vec!["--json", "key", "status"], "key"),
    ] {
        let output = sandbox.run(&args);
        let parsed = json(&output);
        assert_eq!(parsed["schema_version"], 1, "for {command}");
        assert_eq!(parsed["command"], command);
    }
}

#[test]
fn json_stdout_stays_parseable_even_though_the_export_logs_progress() {
    // The single most breakable property of `--json`: an export emits progress for
    // every step, and if any of it reached stdout the document would not parse.
    let sandbox = Sandbox::new();
    let output = sandbox.run(&[
        "--json",
        "export",
        &sandbox.project().display().to_string(),
        "--out",
        &sandbox.out().display().to_string(),
    ]);

    let parsed = json(&output);
    assert_eq!(parsed["command"], "export");
    assert_eq!(parsed["successful"], true);
    assert!(
        !stderr(&output).is_empty(),
        "progress should still be reported"
    );
}

#[test]
fn errors_go_to_stderr_so_stdout_never_carries_an_error_where_a_result_was_promised() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&["--json", "scan", "definitely-not-a-directory-9f3b"]);

    assert_eq!(code(&output), 1);
    assert!(
        stdout(&output).trim().is_empty(),
        "stdout must stay empty on failure, got: {}",
        stdout(&output)
    );
    assert!(stderr(&output).contains("error") || stderr(&output).contains("does not exist"));
}

#[test]
fn help_and_version_work_and_exit_zero() {
    let sandbox = Sandbox::new();
    for args in [vec!["--help"], vec!["--version"], vec!["export", "--help"]] {
        let output = sandbox.run(&args);
        assert_eq!(code(&output), 0, "for {args:?}");
        assert!(!stdout(&output).is_empty(), "for {args:?}");
    }
}

#[test]
fn completions_prints_a_script_for_every_supported_shell() {
    let sandbox = Sandbox::new();
    for shell in ["bash", "zsh", "fish", "powershell", "elvish"] {
        let output = sandbox.run(&["completions", shell]);
        assert_eq!(code(&output), 0, "for shell {shell}");
        let script = stdout(&output);
        assert!(!script.is_empty(), "for shell {shell}");
        assert!(
            script.contains("codepack"),
            "the generated script should reference the binary name for {shell}"
        );
    }
}

/// Not offered on `--help` (audit 2026-09-07, L-1/L-10: this is the packaging step's
/// tool, not a user-facing command), but still real: `cargo xtask package` runs it
/// exactly this way — through the compiled binary, not by calling into the crate as a
/// library, since it has no library target — to produce
/// `usr/share/man/man1/codepack.1.gz`.
#[test]
fn manpage_prints_roff_naming_the_binary() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&["manpage"]);
    assert_eq!(code(&output), 0);
    let page = stdout(&output);
    assert!(!page.is_empty());
    assert!(page.contains("codepack"));
    assert!(
        page.contains(".TH codepack 1"),
        "expected a roff man page with a .TH title line, got: {}",
        &page[..page.len().min(120)]
    );
}

#[test]
fn manpage_is_not_advertised_on_help() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&["--help"]);
    assert!(
        !stdout(&output).contains("manpage"),
        "the packaging-only command must stay hidden from --help"
    );
}
