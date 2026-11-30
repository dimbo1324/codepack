use crate::error::SectionResult;
use crate::exec::CommandSpec;

use super::Ctx;

/// A section that is only a list of listings, written as data rather than code.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Step {
    /// A Windows PowerShell script: label, script.
    Ps(&'static str, &'static str),
    /// A command: label, program, arguments.
    Cmd(&'static str, &'static str, &'static [&'static str]),
    Note(&'static str),
}

impl Ctx<'_> {
    /// Runs each step in order; stops early when cancelled or out of time.
    pub(crate) fn steps(&mut self, steps: &[Step]) -> SectionResult {
        for step in steps {
            self.check()?;
            match *step {
                Step::Ps(label, script) => {
                    self.ps(label, script);
                }
                Step::Cmd(label, program, args) => {
                    self.show(label, &CommandSpec::new(program, args));
                }
                Step::Note(text) => self.note(text),
            }
        }
        Ok(())
    }
}
