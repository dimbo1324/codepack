//! The arguments of `homedeck onefile`.

use std::path::PathBuf;

use clap::{Args, ValueEnum};

use super::ProjectArgs;

#[derive(Debug, Args)]
pub(crate) struct OnefileArgs {
    #[command(flatten)]
    pub project: ProjectArgs,

    /// File to write. Defaults to `<project>-source.<ext>` on the Desktop.
    #[arg(long, value_name = "FILE")]
    pub out: Option<PathBuf>,

    /// Output format.
    #[arg(long, value_enum, default_value_t = OnefileFormat::Md)]
    pub format: OnefileFormat,

    /// How each file's path is written.
    #[arg(long, value_enum, default_value_t = OnefilePaths::Relative)]
    pub paths: OnefilePaths,

    /// Start the document with a tree of the files it holds.
    #[arg(long)]
    pub tree: bool,

    /// Split the output into `<name>.part1.<ext>`, `<name>.part2.<ext>`, ... of at most
    /// about N tokens each. Accepts `200000`, `200k` or `1M`. A file is never cut in
    /// half: one larger than the limit gets a part of its own, with a warning.
    #[arg(long, value_name = "N", value_parser = parse_split_tokens)]
    pub split_tokens: Option<u64>,

    /// Only the files that changed: the uncommitted ones in Git, or those added or
    /// modified since the last successful `export` of this project. Without this flag
    /// the project's configured diff mode applies; `git-ref` is not available here.
    #[arg(long, value_enum, value_name = "SCOPE", conflicts_with = "diff")]
    pub changed: Option<ChangedScope>,

    /// Include this file although ignore rules, the budget or the chosen scope would
    /// leave it out. Never overrides the safety mode. Repeatable. As in the export's
    /// per-file choices, a bare file name matches that name in every folder.
    #[arg(long, value_name = "PATH")]
    pub include: Vec<PathBuf>,

    /// Leave this file out. Repeatable, and matched like `--include`.
    #[arg(long, value_name = "PATH")]
    pub exclude: Vec<PathBuf>,

    /// Report the files, size, token estimate and number of parts, and write nothing.
    #[arg(long)]
    pub dry_run: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum OnefileFormat {
    Md,
    Txt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum OnefilePaths {
    Relative,
    Absolute,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum ChangedScope {
    /// Modified and untracked files of the Git working tree.
    Uncommitted,
    /// Added or modified since the last successful export.
    LastExport,
}

/// A token count of at least one, in the units `--budget` accepts.
fn parse_split_tokens(raw: &str) -> Result<u64, String> {
    match crate::settings::parse_budget(raw)? {
        crate::settings::BudgetSpec::Tokens(tokens) if tokens > 0 => Ok(tokens),
        _ => Err(format!(
            "`{raw}` is not a number of tokens; use a positive number, optionally with k or M"
        )),
    }
}
