use super::*;
use clap::CommandFactory;

#[test]
fn the_command_definition_is_internally_consistent() {
    // clap's own audit: catches duplicate flags, bad defaults and broken value
    // parsers at test time rather than at a user's first invocation.
    Cli::command().debug_assert();
}

#[test]
fn every_command_roadmap_names_exists() {
    for argv in [
        vec!["codepack", "export", "."],
        vec!["codepack", "preview", "."],
        vec!["codepack", "scan", "."],
        vec!["codepack", "history"],
        vec!["codepack", "doctor"],
        vec!["codepack", "sanitize", "--source", ".", "--out", "../out"],
    ] {
        assert!(
            Cli::try_parse_from(&argv).is_ok(),
            "failed to parse {argv:?}"
        );
    }
}

#[test]
fn json_is_accepted_on_every_command_not_just_some() {
    for argv in [
        vec!["codepack", "--json", "export", "."],
        vec!["codepack", "export", ".", "--json"],
        vec!["codepack", "doctor", "--json"],
        vec!["codepack", "history", "--json"],
        vec![
            "codepack", "sanitize", "--source", ".", "--out", "../out", "--json",
        ],
    ] {
        assert!(
            Cli::try_parse_from(&argv).is_ok(),
            "failed to parse {argv:?}"
        );
    }
}

#[test]
fn the_project_path_defaults_to_the_current_directory() {
    let cli = Cli::try_parse_from(["codepack", "preview"]).unwrap();
    match cli.command {
        Command::Preview(args) => assert_eq!(args.project.path, PathBuf::from(".")),
        other => panic!("expected preview, got {other:?}"),
    }
}

#[test]
fn budget_units_are_parsed_by_the_argument_parser_itself() {
    let cli = Cli::try_parse_from(["codepack", "export", ".", "--budget", "200k"]).unwrap();
    match cli.command {
        Command::Export(args) => assert_eq!(
            args.project.budget,
            Some(crate::settings::BudgetSpec::Tokens(200_000))
        ),
        other => panic!("expected export, got {other:?}"),
    }
}

#[test]
fn an_invalid_enum_value_is_a_usage_error_not_a_silent_default() {
    let error =
        Cli::try_parse_from(["codepack", "export", ".", "--safe-mode", "paranoid"]).unwrap_err();
    assert_eq!(error.exit_code(), crate::exit::BAD_ARGUMENTS);
}

/// A value that *looks* like a number but is not one stays a usage error. A value
/// that looks like nothing in particular is a model name now, so it is no longer
/// decidable at parse time — an unknown model is a resolution failure (exit 1),
/// reported by `settings`, not a usage error.
#[test]
fn a_malformed_numeric_budget_is_a_usage_error_too() {
    let error = Cli::try_parse_from(["codepack", "export", ".", "--budget", "12kb"]).unwrap_err();
    assert_eq!(error.exit_code(), crate::exit::BAD_ARGUMENTS);
}

#[test]
fn a_model_name_budget_parses_and_is_resolved_later() {
    let cli = Cli::try_parse_from(["codepack", "export", ".", "--budget", "Claude"]).unwrap();
    match cli.command {
        Command::Export(args) => assert_eq!(
            args.project.budget,
            Some(crate::settings::BudgetSpec::Model("Claude".to_string()))
        ),
        other => panic!("expected export, got {other:?}"),
    }
}

#[test]
fn enum_values_map_to_exactly_what_config_expects() {
    use codepack_core::config::{DIFF_EXPORT_MODES, SAFE_EXPORT_MODES};

    for mode in [SafeMode::Safe, SafeMode::Balanced, SafeMode::Full] {
        assert!(
            SAFE_EXPORT_MODES.contains(&mode.as_config_value()),
            "{mode:?} maps to a value Config does not accept"
        );
    }
    for mode in [
        DiffMode::All,
        DiffMode::LastExport,
        DiffMode::GitRef,
        DiffMode::Uncommitted,
    ] {
        assert!(
            DIFF_EXPORT_MODES.contains(&mode.as_config_value()),
            "{mode:?} maps to a value Config does not accept"
        );
    }
}

#[test]
fn onefile_flags_parse_and_conflicting_selectors_are_usage_errors() {
    let cli = Cli::try_parse_from([
        "codepack",
        "onefile",
        ".",
        "--tree",
        "--split-tokens",
        "50k",
        "--changed",
        "last-export",
        "--include",
        "a",
        "--include",
        "b",
        "--exclude",
        "c",
        "--dry-run",
    ])
    .unwrap();
    let Command::Onefile(args) = cli.command else {
        panic!("expected onefile");
    };
    assert!(args.tree && args.dry_run);
    assert_eq!(args.split_tokens, Some(50_000));
    assert_eq!(args.changed, Some(ChangedScope::LastExport));
    assert_eq!(args.include.len(), 2);
    assert_eq!(args.exclude, [PathBuf::from("c")]);

    for argv in [
        vec!["codepack", "onefile", "--split-tokens", "0"],
        vec!["codepack", "onefile", "--split-tokens", "Claude"],
        vec!["codepack", "onefile", "--changed", "all"],
        vec![
            "codepack",
            "onefile",
            "--changed",
            "uncommitted",
            "--diff",
            "all",
        ],
        vec!["codepack", "history", "--compare", "1"],
        vec!["codepack", "history", "--compare", "1", "2", "--limit", "3"],
        vec!["codepack", "history", "--compare", "1", "2", "--path", "."],
        vec!["codepack", "history", "--compare", "one", "2"],
    ] {
        let error = Cli::try_parse_from(&argv).unwrap_err();
        assert_eq!(error.exit_code(), crate::exit::BAD_ARGUMENTS, "{argv:?}");
    }
}
