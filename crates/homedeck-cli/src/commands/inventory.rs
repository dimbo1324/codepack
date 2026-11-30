//! `homedeck inventory` — a read-only record of this computer before a reinstall or a
//! move to a new one. The work is `homedeck-inventory`'s; this is the questions, the
//! progress lines on stderr, and the result.
//!
//! Each question waits [`homedeck_inventory::QUESTION_TIMEOUT_SECS`] seconds on a
//! terminal and then takes its default, which is yes. `--yes`, or a stdin that is not a
//! terminal, takes the defaults at once. No file manager is opened.

use std::io::{BufRead, IsTerminal, Write};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::Duration;

use homedeck_core::CancellationToken;
use homedeck_inventory::{
    InventoryOptions, InventoryReport, Phase, QUESTION_CONTINUE_WITHOUT_ADMIN,
    QUESTION_INCLUDE_SECRETS, Question, Status,
};
use serde::Serialize;

use crate::cli::InventoryArgs;
use crate::error::Result;
use crate::exit::Outcome;
use crate::output::{self, Format};

#[derive(Debug, Serialize)]
struct Payload<'a> {
    /// Not flattened: the report carries its own `schema_version`.
    result: &'a InventoryReport,
}

pub(crate) fn run(args: &InventoryArgs, format: Format) -> Result<Outcome> {
    let plan = homedeck_inventory::plan();
    let interactive =
        !args.yes && std::io::stdin().is_terminal() && std::io::stderr().is_terminal();
    let mut options = InventoryOptions {
        destination: args.out.clone(),
        sections: args.sections.clone(),
        ..InventoryOptions::default()
    };
    let answers = interactive.then(spawn_reader);
    for question in &plan.questions {
        let answer = if question.id == QUESTION_INCLUDE_SECRETS && args.no_secrets {
            false
        } else if let Some(answers) = &answers {
            ask(question, answers)
        } else {
            question.default_answer
        };
        match question.id.as_str() {
            QUESTION_CONTINUE_WITHOUT_ADMIN => options.continue_without_admin = answer,
            QUESTION_INCLUDE_SECRETS => options.include_secrets = answer,
            _ => {}
        }
    }
    if args.no_secrets {
        options.include_secrets = false;
    }

    let cancel = CancellationToken::new();
    let report = homedeck_inventory::run(&options, &cancel, &|event| {
        if event.phase == Phase::Finished {
            let status = event.status.map_or("", Status::label);
            output::note(format!(
                "[{}/{}] {}: {status}",
                event.index, event.total, event.title
            ));
        }
    })?;

    if format.is_json() {
        output::emit_json("inventory", Payload { result: &report })?;
    } else {
        print_human(&report);
    }
    Ok(if report.cancelled {
        Outcome::Incomplete
    } else {
        Outcome::Success
    })
}

fn print_human(report: &InventoryReport) {
    output::line(format!("Inventory written to {}", report.folder));
    output::line(format!(
        "{} sections in {:.1} s: {} ok, {} partial, {} failed, {} timed out, {} skipped, {} not available",
        report.sections.len(),
        report.duration_ms as f64 / 1000.0,
        report.counts.ok,
        report.counts.partial,
        report.counts.failed,
        report.counts.timed_out,
        report.counts.skipped,
        report.counts.unavailable,
    ));
    for section in report
        .sections
        .iter()
        .filter(|s| !matches!(s.status, Status::Ok | Status::Unavailable))
    {
        output::line(format!(
            "  {}: {}{}",
            section.title,
            section.status.label(),
            section
                .reason
                .as_deref()
                .map_or(String::new(), |r| format!(" - {r}"))
        ));
    }
    if report.include_secrets {
        output::line("The SECRETS folder holds passwords and keys: keep it private.");
    }
}

/// Reads `y`/`n` words: empty means the default, anything unclear asks again.
pub(crate) fn parse_answer(text: &str, default: bool) -> Option<bool> {
    match text.trim().to_lowercase().as_str() {
        "" => Some(default),
        "y" | "yes" | "д" | "да" => Some(true),
        "n" | "no" | "н" | "нет" => Some(false),
        _ => None,
    }
}

/// One reader for every question, so a line typed after a countdown ended is not read
/// by a thread left over from the question before.
fn spawn_reader() -> Receiver<String> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let stdin = std::io::stdin();
        for line in stdin.lock().lines() {
            let Ok(line) = line else { break };
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    receiver
}

/// Asks on the terminal, one countdown line, and takes the default when time runs out.
fn ask(question: &Question, receiver: &Receiver<String>) -> bool {
    let default_word = if question.default_answer { "yes" } else { "no" };
    let mut remaining = question.timeout_secs;
    loop {
        let mut stderr = std::io::stderr().lock();
        let _ = write!(
            stderr,
            "\r{} [y/n, Enter = {default_word}] ({remaining} s) ",
            question.prompt
        );
        let _ = stderr.flush();
        drop(stderr);
        match receiver.recv_timeout(Duration::from_secs(1)) {
            Ok(line) => match parse_answer(&line, question.default_answer) {
                Some(answer) => {
                    output::note("");
                    return answer;
                }
                None => output::note("\nPlease answer y or n."),
            },
            Err(RecvTimeoutError::Timeout) => {
                remaining = remaining.saturating_sub(1);
                if remaining == 0 {
                    output::note(format!("\nNo answer: taking the default ({default_word})."));
                    return question.default_answer;
                }
            }
            Err(RecvTimeoutError::Disconnected) => return question.default_answer,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enter_takes_the_default_and_words_are_understood() {
        assert_eq!(parse_answer("", true), Some(true));
        assert_eq!(parse_answer("\n", false), Some(false));
        assert_eq!(parse_answer(" Yes ", false), Some(true));
        assert_eq!(parse_answer("N", true), Some(false));
        assert_eq!(parse_answer("да", false), Some(true));
        assert_eq!(parse_answer("maybe", true), None);
    }
}
