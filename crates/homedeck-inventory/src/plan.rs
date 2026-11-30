use serde::{Deserialize, Serialize};

use crate::catalog::{self, SectionDef};
use crate::model::{AdminNeed, Group};
use crate::os::Os;

/// How long a front end waits for an answer before taking [`Question::default_answer`].
pub const QUESTION_TIMEOUT_SECS: u64 = 60;

pub const QUESTION_CONTINUE_WITHOUT_ADMIN: &str = "continue_without_admin";
pub const QUESTION_INCLUDE_SECRETS: &str = "include_secrets";

/// A yes/no question the front end puts to the person before a run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    /// The option the answer sets: `continue_without_admin` or `include_secrets`.
    pub id: String,
    pub prompt: String,
    pub default_answer: bool,
    pub timeout_secs: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedSection {
    pub id: String,
    pub title: String,
    pub group: Group,
    /// `false` when this OS has no equivalent; `note` says why.
    pub available: bool,
    pub admin: AdminNeed,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryPlan {
    pub os: Os,
    pub elevated: bool,
    /// Where the result folder goes when no destination is named.
    pub default_destination: Option<String>,
    pub questions: Vec<Question>,
    pub sections: Vec<PlannedSection>,
}

/// What this machine's run would ask and cover, without running anything.
pub fn plan() -> InventoryPlan {
    let os = Os::current();
    plan_for(
        os,
        homedeck_system::is_elevated(),
        &catalog::for_os(os),
        homedeck_core::desktop_dir().map(|path| path.display().to_string()),
    )
}

pub(crate) fn plan_for(
    os: Os,
    elevated: bool,
    defs: &[SectionDef],
    default_destination: Option<String>,
) -> InventoryPlan {
    let mut questions = Vec::new();
    if !elevated {
        let needing: Vec<&str> = defs
            .iter()
            .filter(|def| {
                def.imp
                    .is_some_and(|imp| imp.admin() == AdminNeed::Required)
            })
            .map(|def| def.title)
            .collect();
        questions.push(Question {
            id: QUESTION_CONTINUE_WITHOUT_ADMIN.to_string(),
            prompt: format!(
                "This is not running with administrator rights, so {} section(s) will be \
                 skipped and others may be incomplete. Continue anyway?",
                needing.len()
            ),
            default_answer: true,
            timeout_secs: QUESTION_TIMEOUT_SECS,
        });
    }
    questions.push(Question {
        id: QUESTION_INCLUDE_SECRETS.to_string(),
        prompt: "Include secrets (Wi-Fi passwords, disk-encryption recovery keys, product keys) \
                 in a separate SECRETS folder? They are never put in the reports."
            .to_string(),
        default_answer: true,
        timeout_secs: QUESTION_TIMEOUT_SECS,
    });
    InventoryPlan {
        os,
        elevated,
        default_destination,
        questions,
        sections: defs
            .iter()
            .map(|def| PlannedSection {
                id: def.id.to_string(),
                title: def.title.to_string(),
                group: def.group,
                available: def.imp.is_some(),
                admin: def.imp.map_or(AdminNeed::No, |imp| imp.admin()),
                note: def.imp.is_none().then(|| def.unavailable.to_string()),
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::catalog::Imp;
    use crate::ctx::Ctx;
    use crate::error::SectionResult;

    fn nothing(_: &mut Ctx<'_>) -> SectionResult {
        Ok(())
    }

    fn defs() -> Vec<SectionDef> {
        let make = |id, imp| SectionDef {
            id,
            title: id,
            group: Group::System,
            timeout: Duration::from_secs(1),
            imp,
            unavailable: "no equivalent",
        };
        vec![
            make("open", Some(Imp::Code(nothing, AdminNeed::No))),
            make("admin_only", Some(Imp::Code(nothing, AdminNeed::Required))),
            make("absent", None),
        ]
    }

    #[test]
    fn an_unelevated_run_is_asked_about_continuing_and_about_secrets() {
        let plan = plan_for(Os::Windows, false, &defs(), None);
        let ids: Vec<_> = plan.questions.iter().map(|q| q.id.as_str()).collect();
        assert_eq!(ids, ["continue_without_admin", "include_secrets"]);
        assert!(plan.questions.iter().all(|q| q.default_answer));
        assert!(plan.questions.iter().all(|q| q.timeout_secs == 60));
        assert!(plan.questions[0].prompt.contains("1 section"));
    }

    #[test]
    fn an_elevated_run_is_only_asked_about_secrets() {
        let plan = plan_for(Os::Linux, true, &defs(), None);
        let ids: Vec<_> = plan.questions.iter().map(|q| q.id.as_str()).collect();
        assert_eq!(ids, ["include_secrets"]);
    }

    #[test]
    fn sections_say_what_they_need_and_what_is_missing() {
        let plan = plan_for(Os::Macos, true, &defs(), None);
        let by_id = |id: &str| plan.sections.iter().find(|s| s.id == id).unwrap();

        assert_eq!(by_id("admin_only").admin, AdminNeed::Required);
        assert!(by_id("open").available);
        assert!(!by_id("absent").available);
        assert_eq!(by_id("absent").note.as_deref(), Some("no equivalent"));
    }

    #[test]
    fn the_real_catalog_plans_on_every_os() {
        for os in [Os::Windows, Os::Macos, Os::Linux] {
            let plan = plan_for(os, false, &catalog::for_os(os), None);
            assert!(!plan.sections.is_empty());
            assert!(plan.sections.iter().any(|s| s.available));
        }
    }
}
