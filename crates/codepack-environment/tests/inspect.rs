//! End to end against an injected environment. The "tools" are scripts written by the
//! test, so nothing here depends on what the machine has installed beyond the system
//! shell that runs them.

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use codepack_core::CancellationToken;
use codepack_environment::{EnvironmentReport, Host, MASK, ProbeOptions, ToolInfo, inspect_host};

/// One behaviour written for both shells; each platform reads only its own.
struct Script {
    #[cfg_attr(not(windows), expect(dead_code))]
    windows: &'static str,
    #[cfg_attr(not(unix), expect(dead_code))]
    unix: &'static str,
}

const NEVER_ENDS: Script = Script {
    windows: ":again\r\ngoto again\r\n",
    unix: "while :; do /bin/sleep 1; done\n",
};

fn install(directory: &Path, name: &str, script: &Script) {
    fs::create_dir_all(directory).unwrap();
    #[cfg(windows)]
    fs::write(
        directory.join(format!("{name}.cmd")),
        format!("@echo off\r\n{}", script.windows),
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        let path = directory.join(name);
        fs::write(&path, format!("#!/bin/sh\n{}", script.unix)).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

fn host_with_path(directories: &[&Path]) -> Host {
    Host::from_variables([("PATH", std::env::join_paths(directories).unwrap())])
}

/// Generous, so a loaded machine does not turn a script into a timeout.
fn patient() -> ProbeOptions {
    ProbeOptions {
        timeout: Duration::from_secs(60),
    }
}

fn inspect(host: &Host, options: &ProbeOptions) -> EnvironmentReport {
    inspect_host(host, options, &CancellationToken::new())
}

fn tool<'a>(report: &'a EnvironmentReport, id: &str) -> &'a ToolInfo {
    report.tools.iter().find(|tool| tool.id == id).unwrap()
}

#[test]
fn an_empty_path_reports_every_tool_as_missing() {
    let report = inspect(&Host::default(), &patient());

    assert_eq!(report.tools.len(), 27);
    for tool in &report.tools {
        assert_eq!(tool.status, "missing", "{}", tool.id);
        assert_eq!((&tool.version, &tool.path), (&None, &None), "{}", tool.id);
    }
    assert!(report.path_entries.is_empty());
    assert!(report.variables.is_empty());
    assert_eq!(report.os, std::env::consts::OS);
    assert_eq!(report.arch, std::env::consts::ARCH);
}

#[test]
fn a_tool_on_the_path_is_found_with_its_version_and_location() {
    let dir = tempfile::tempdir().unwrap();
    install(
        dir.path(),
        "git",
        &Script {
            windows: "echo git version 2.44.0.windows.1\r\n",
            unix: "echo 'git version 2.44.0.windows.1'\n",
        },
    );

    let report = inspect(&host_with_path(&[dir.path()]), &patient());

    let git = tool(&report, "git");
    assert_eq!(git.status, "found");
    assert_eq!(git.name, "Git");
    assert_eq!(git.version.as_deref(), Some("2.44.0.windows.1"));
    let path = git.path.as_deref().unwrap();
    assert!(Path::new(path).starts_with(dir.path()), "{path}");
    assert_eq!(tool(&report, "node").status, "missing");
}

#[test]
fn the_first_directory_on_the_path_wins() {
    let first = tempfile::tempdir().unwrap();
    let second = tempfile::tempdir().unwrap();
    install(
        first.path(),
        "node",
        &Script {
            windows: "echo v1.0.0\r\n",
            unix: "echo v1.0.0\n",
        },
    );
    install(
        second.path(),
        "node",
        &Script {
            windows: "echo v2.0.0\r\n",
            unix: "echo v2.0.0\n",
        },
    );

    let report = inspect(&host_with_path(&[first.path(), second.path()]), &patient());

    assert_eq!(tool(&report, "node").version.as_deref(), Some("1.0.0"));
}

#[test]
fn a_directory_with_spaces_and_shell_characters_runs_as_written() {
    let dir = tempfile::tempdir().unwrap();
    let awkward = dir.path().join("a b & (c) ^ d");
    install(
        &awkward,
        "npm",
        &Script {
            windows: "echo 10.8.1\r\n",
            unix: "echo 10.8.1\n",
        },
    );

    let report = inspect(&host_with_path(&[&awkward]), &patient());

    assert_eq!(tool(&report, "npm").status, "found");
    assert_eq!(tool(&report, "npm").version.as_deref(), Some("10.8.1"));
}

#[test]
fn a_version_printed_on_standard_error_is_read() {
    let dir = tempfile::tempdir().unwrap();
    install(
        dir.path(),
        "java",
        &Script {
            windows: "echo openjdk version 21.0.1 1>&2\r\n",
            unix: "echo 'openjdk version \"21.0.1\"' >&2\n",
        },
    );

    let report = inspect(&host_with_path(&[dir.path()]), &patient());

    assert_eq!(tool(&report, "java").version.as_deref(), Some("21.0.1"));
}

#[test]
fn the_agreed_argument_reaches_the_tool() {
    let dir = tempfile::tempdir().unwrap();
    install(
        dir.path(),
        "kubectl",
        &Script {
            windows: "if \"%1 %2\"==\"version --client\" echo Client Version: v1.31.0\r\n",
            unix: "[ \"$*\" = 'version --client' ] && echo 'Client Version: v1.31.0'\n",
        },
    );

    let report = inspect(&host_with_path(&[dir.path()]), &patient());

    assert_eq!(tool(&report, "kubectl").version.as_deref(), Some("1.31.0"));
}

#[test]
fn a_failing_tool_is_an_error_unless_it_only_printed_its_banner() {
    let dir = tempfile::tempdir().unwrap();
    let failing = Script {
        windows: "echo broken 9.9.9\r\nexit /b 7\r\n",
        unix: "echo 'broken 9.9.9'\nexit 7\n",
    };
    install(dir.path(), "cargo", &failing);
    install(dir.path(), "rar", &failing);
    install(
        dir.path(),
        "7z",
        &Script {
            windows: "exit /b 7\r\n",
            unix: "exit 7\n",
        },
    );

    let report = inspect(&host_with_path(&[dir.path()]), &patient());

    let cargo = tool(&report, "cargo");
    assert_eq!(cargo.status, "error");
    assert_eq!(cargo.version, None);
    assert!(cargo.path.is_some());
    assert_eq!(tool(&report, "rar").status, "found");
    assert_eq!(tool(&report, "rar").version.as_deref(), Some("9.9.9"));
    assert_eq!(tool(&report, "7z").status, "error");
}

#[test]
fn a_tool_waiting_for_input_gets_end_of_file() {
    let dir = tempfile::tempdir().unwrap();
    install(
        dir.path(),
        "php",
        &Script {
            windows: "set /p ANSWER=\r\necho PHP 8.3.0\r\nexit /b 0\r\n",
            unix: "/bin/cat >/dev/null\necho 'PHP 8.3.0'\n",
        },
    );

    let report = inspect(&host_with_path(&[dir.path()]), &patient());

    assert_eq!(tool(&report, "php").status, "found");
}

#[test]
fn endless_output_is_cut_off_without_losing_the_version() {
    let dir = tempfile::tempdir().unwrap();
    install(
        dir.path(),
        "make",
        &Script {
            windows: "echo GNU Make 4.4.1\r\nfor /l %%i in (1,1,4000) do echo 0123456789012345678901234567890123456789\r\n",
            unix: "echo 'GNU Make 4.4.1'\ni=0\nwhile [ $i -lt 4000 ]; do echo 0123456789012345678901234567890123456789; i=$((i+1)); done\n",
        },
    );

    let report = inspect(&host_with_path(&[dir.path()]), &patient());

    assert_eq!(tool(&report, "make").version.as_deref(), Some("4.4.1"));
}

#[test]
fn a_tool_that_never_ends_is_killed_at_the_deadline() {
    let dir = tempfile::tempdir().unwrap();
    install(dir.path(), "gh", &NEVER_ENDS);
    let options = ProbeOptions {
        timeout: Duration::from_millis(700),
    };
    let started = Instant::now();

    let report = inspect(&host_with_path(&[dir.path()]), &options);

    let gh = tool(&report, "gh");
    assert_eq!(gh.status, "timeout");
    assert_eq!(gh.version, None);
    assert!(gh.path.is_some());
    assert!(
        started.elapsed() < Duration::from_secs(30),
        "{:?}",
        started.elapsed()
    );
}

#[test]
fn killing_a_tool_also_ends_what_it_started() {
    let dir = tempfile::tempdir().unwrap();
    // The tool waits on a child that keeps writing. Both loops are bounded, so a child
    // that did survive would not outlive the test run by long.
    install(
        dir.path(),
        "ruby",
        &Script {
            windows: "\"%ComSpec%\" /d /c call \"%~dp0inner.bat\"\r\n",
            unix: "/bin/sh \"$(/usr/bin/dirname \"$0\")/inner.sh\"\n:\n",
        },
    );
    fs::write(
        dir.path().join("inner.bat"),
        "@echo off\r\nfor /l %%i in (1,1,1000000) do echo x>>\"%~dp0heartbeat\"\r\n",
    )
    .unwrap();
    fs::write(
        dir.path().join("inner.sh"),
        "i=0\nwhile [ $i -lt 600 ]; do echo x >> \"$(/usr/bin/dirname \"$0\")/heartbeat\"; \
         /bin/sleep 0.05; i=$((i+1)); done\n",
    )
    .unwrap();
    let options = ProbeOptions {
        timeout: Duration::from_secs(8),
    };

    let report = inspect(&host_with_path(&[dir.path()]), &options);

    assert_eq!(tool(&report, "ruby").status, "timeout");
    let heartbeat = dir.path().join("heartbeat");
    let size = || fs::metadata(&heartbeat).unwrap().len();
    std::thread::sleep(Duration::from_millis(500));
    let settled = size();
    assert!(settled > 0, "the child never ran");
    std::thread::sleep(Duration::from_millis(700));
    assert_eq!(size(), settled, "the child is still running");
}

#[test]
fn cancelling_stops_running_probes_and_leaves_them_out() {
    let dir = tempfile::tempdir().unwrap();
    install(dir.path(), "docker", &NEVER_ENDS);
    let host = host_with_path(&[dir.path()]);
    let cancel = CancellationToken::new();
    let started = Instant::now();

    let report = std::thread::scope(|scope| {
        scope.spawn(|| {
            std::thread::sleep(Duration::from_millis(700));
            cancel.cancel();
        });
        inspect_host(&host, &patient(), &cancel)
    });

    assert!(
        started.elapsed() < Duration::from_secs(30),
        "{:?}",
        started.elapsed()
    );
    assert!(report.tools.iter().all(|tool| tool.id != "docker"));
}

#[test]
fn a_cancelled_token_probes_nothing() {
    let cancel = CancellationToken::new();
    cancel.cancel();
    let host = Host::from_variables([("PATH", "x"), ("HOME", "y")]);

    let report = inspect_host(&host, &patient(), &cancel);

    assert!(report.tools.is_empty());
    assert!(report.variables.is_empty());
    assert!(report.path_entries.is_empty());
}

#[test]
fn path_entries_are_flagged_for_absence_and_repetition() {
    let dir = tempfile::tempdir().unwrap();
    let real = dir.path().join("Tools");
    fs::create_dir(&real).unwrap();
    let absent = dir.path().join("absent");
    let trailing = real.join("");
    let recased = dir.path().join("tools");
    let relative = Path::new("src");

    let report = inspect(
        &host_with_path(&[&real, &absent, &trailing, &recased, relative, &absent]),
        &patient(),
    );

    let flags: Vec<(bool, bool)> = report
        .path_entries
        .iter()
        .map(|entry| (entry.exists, entry.duplicate))
        .collect();
    assert_eq!(
        flags,
        [
            (true, false),
            (false, false),
            (true, true),
            // On a case-insensitive file system `tools` is `Tools` again.
            (recased.is_dir(), cfg!(windows)),
            // `src` exists beside this test, but a relative entry is never looked up.
            (false, false),
            (false, true),
        ]
    );
}

#[test]
fn variables_are_sorted_and_hidden_windows_entries_are_dropped() {
    let host = Host::from_variables([("zulu", "1"), ("=C:", r"C:\x"), ("Alpha", "2")]);

    let report = inspect(&host, &patient());

    let names: Vec<&str> = report
        .variables
        .iter()
        .map(|variable| variable.name.as_str())
        .collect();
    assert_eq!(names, ["Alpha", "zulu"]);
}

#[test]
fn no_secret_reaches_any_part_of_the_report() {
    let provider = ["gh", "p_", "R7kQ2mXv9LpW4tYz8NbC1dHfJ6sA3eUgT5oi"].concat();
    let plain_password = "hunter2-correct-horse";
    let random = "Kq7mZ2xVb9LpW4tYz8Nc1RdHf6Js3Ae5";
    let dir = tempfile::tempdir().unwrap();
    // A tool that talks about secrets, and a directory named after one.
    install(
        dir.path(),
        "git",
        &Script {
            windows: "echo Picked up OPTIONS: --password=hunter2-correct-horse\r\necho token=hunter2-correct-horse\r\necho git version 2.44.0\r\n",
            unix: "echo 'Picked up OPTIONS: --password=hunter2-correct-horse'\necho 'token=hunter2-correct-horse'\necho 'git version 2.44.0'\n",
        },
    );
    let secret_dir = dir.path().join(&provider);
    install(
        &secret_dir,
        "node",
        &Script {
            windows: "echo v22.0.0\r\n",
            unix: "echo v22.0.0\n",
        },
    );
    let path = std::env::join_paths([dir.path(), &secret_dir]).unwrap();
    let host = Host::from_variables([
        ("PATH".into(), path),
        ("DB_PASSWORD".into(), plain_password.into()),
        ("BUILD_CACHE".into(), random.into()),
        ("UPSTREAM".into(), provider.clone().into()),
        (
            "HTTP_PROXY".into(),
            format!("http://svc:{plain_password}@proxy.test:3128").into(),
        ),
        (
            "SQL".into(),
            std::ffi::OsString::from(format!("Server=db;Pwd={plain_password};")),
        ),
        (std::ffi::OsString::from(&provider), "1".into()),
    ]);

    let report = inspect(&host, &patient());

    assert_eq!(tool(&report, "git").version.as_deref(), Some("2.44.0"));
    assert_eq!(tool(&report, "node").status, "found");
    assert_eq!(tool(&report, "node").path.as_deref(), Some(MASK));
    assert_eq!(report.path_entries[1].path, MASK);
    assert!(report.path_entries[1].exists);

    for rendered in [
        serde_json::to_string(&report).unwrap(),
        format!("{report:?}"),
        format!("{host:?}"),
    ] {
        for secret in [provider.as_str(), plain_password, random] {
            assert!(!rendered.contains(secret), "{secret} appears in {rendered}");
        }
        // Not even a recognisable piece of one.
        for fragment in ["R7kQ2mXv9L", "hunter2", "Kq7mZ2xVb9"] {
            assert!(
                !rendered.contains(fragment),
                "{fragment} appears in {rendered}"
            );
        }
    }
}

#[test]
fn the_report_serialises_with_the_agreed_field_names() {
    let dir = tempfile::tempdir().unwrap();
    let report = inspect(&host_with_path(&[dir.path()]), &patient());

    let value = serde_json::to_value(report).unwrap();

    for key in ["os", "arch", "tools", "variables", "path_entries"] {
        assert!(value.get(key).is_some(), "{key}");
    }
    for key in ["id", "name", "version", "path", "status"] {
        assert!(value["tools"][0].get(key).is_some(), "{key}");
    }
    for key in ["name", "value", "masked"] {
        assert!(value["variables"][0].get(key).is_some(), "{key}");
    }
    for key in ["path", "exists", "duplicate"] {
        assert!(value["path_entries"][0].get(key).is_some(), "{key}");
    }
}
