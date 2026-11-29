use std::ffi::OsString;

use super::*;

fn probe<'a>(executable: &'a Path, search_path: &'a OsString) -> Probe<'a> {
    Probe {
        executable,
        arguments: &["--version"],
        search_path,
        timeout: Duration::from_secs(1),
    }
}

#[test]
fn the_command_runs_beside_the_tool_with_the_filtered_path_and_quiet_settings() {
    let directory = std::env::temp_dir();
    let executable = directory.join("tool");
    let search_path = OsString::from("filtered");

    let command = probe(&executable, &search_path).command();

    assert_eq!(command.get_program(), executable.as_os_str());
    assert_eq!(command.get_current_dir(), executable.parent());
    assert_eq!(command.get_args().collect::<Vec<_>>(), ["--version"]);
    let set = |name: &str| {
        command
            .get_envs()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .and_then(|(_, value)| value)
    };
    assert_eq!(set("PATH"), Some(search_path.as_os_str()));
    for (name, value) in [
        ("NoDefaultCurrentDirectoryInExePath", "1"),
        ("COREPACK_ENABLE_NETWORK", "0"),
        ("GOTOOLCHAIN", "local"),
        ("RUSTUP_AUTO_INSTALL", "0"),
    ] {
        assert_eq!(set(name), Some(OsStr::new(value)), "{name}");
    }
}

#[test]
fn a_batch_file_whose_path_would_be_expanded_is_refused() {
    let refused = |path: &str| is_unsafe_batch_path(Path::new(path));

    assert_eq!(refused(r"C:\a%TEMP%b\npm.cmd"), cfg!(windows));
    assert_eq!(refused(r"C:\100%\run.BAT"), cfg!(windows));
    assert!(!refused(r"C:\100%\node.exe"));
    assert!(!refused(r"C:\tools\npm.cmd"));
}

#[test]
fn a_program_that_does_not_exist_fails_without_waiting() {
    let executable = std::env::temp_dir().join("codepack-no-such-program");
    let search_path = OsString::new();

    let outcome = probe(&executable, &search_path).run(&CancellationToken::new());

    assert!(matches!(outcome, Outcome::Failed));
}
