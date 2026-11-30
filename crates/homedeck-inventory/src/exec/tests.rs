use super::*;

fn slow_command() -> CommandSpec {
    if cfg!(windows) {
        CommandSpec::new("ping", &["-n", "30", "127.0.0.1"])
    } else {
        CommandSpec::new("sleep", &["30"])
    }
}

fn quick_command() -> CommandSpec {
    if cfg!(windows) {
        CommandSpec::new("cmd", &["/C", "echo hello"])
    } else {
        CommandSpec::new("echo", &["hello"])
    }
}

#[test]
fn a_command_that_finishes_gives_its_output() {
    let output = SystemRunner.run(
        &quick_command(),
        Duration::from_secs(20),
        &CancellationToken::new(),
    );
    assert!(output.usable(), "{output:?}");
    assert!(output.stdout.contains("hello"));
}

#[test]
fn a_slow_command_is_killed_at_its_deadline() {
    let started = Instant::now();
    let output = SystemRunner.run(
        &slow_command(),
        Duration::from_millis(300),
        &CancellationToken::new(),
    );
    assert_eq!(output.outcome, Outcome::TimedOut);
    assert!(started.elapsed() < Duration::from_secs(15));
}

#[test]
fn the_commands_own_cap_applies_when_it_is_shorter_than_the_budget() {
    let started = Instant::now();
    let output = SystemRunner.run(
        &slow_command().with_timeout(Duration::from_millis(300)),
        Duration::from_secs(60),
        &CancellationToken::new(),
    );
    assert_eq!(output.outcome, Outcome::TimedOut);
    assert!(started.elapsed() < Duration::from_secs(15));
}

#[test]
fn cancelling_stops_a_running_command() {
    let cancel = CancellationToken::new();
    let trigger = cancel.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(200));
        trigger.cancel();
    });
    let started = Instant::now();
    let output = SystemRunner.run(&slow_command(), Duration::from_secs(60), &cancel);
    assert_eq!(output.outcome, Outcome::Cancelled);
    assert!(started.elapsed() < Duration::from_secs(15));
}

#[test]
fn a_missing_program_is_reported_as_not_found() {
    let output = SystemRunner.run(
        &CommandSpec::new("definitely-not-a-program-7c1e", &[] as &[&str]),
        Duration::from_secs(5),
        &CancellationToken::new(),
    );
    assert_eq!(output.outcome, Outcome::NotFound);
}

#[test]
fn a_byte_order_mark_is_dropped() {
    assert_eq!(decode(b"\xEF\xBB\xBFtext"), "text");
}

#[cfg(windows)]
#[test]
fn a_cyrillic_registry_key_name_survives_a_console_tool() {
    let name = "homedeck-тест-ключ";
    let cancel = CancellationToken::new();
    let create = powershell::powershell(&format!(
        "New-Item -Path 'HKCU:\\Software\\{name}' -Force | Out-Null"
    ));
    SystemRunner.run(&create, Duration::from_secs(30), &cancel);
    let listing = SystemRunner.run(
        &CommandSpec::new("reg", &["query", r"HKCU\Software"]),
        Duration::from_secs(30),
        &cancel,
    );
    let remove = powershell::powershell(&format!(
        "Remove-Item -Path 'HKCU:\\Software\\{name}' -Force"
    ));
    SystemRunner.run(&remove, Duration::from_secs(30), &cancel);
    assert!(listing.stdout.contains(name), "{}", listing.stdout);
}
