use homedeck_core::CancellationToken;
use homedeck_environment::{Host, mask_text, masked_variables};

use crate::ctx::Ctx;
use crate::error::SectionResult;
use crate::os::Os;

/// Every variable of this process, secrets masked by the product's own rules.
pub(crate) fn environment_variables(ctx: &mut Ctx<'_>) -> SectionResult {
    write_variables(ctx, &Host::current());
    if ctx.os() == Os::Windows {
        user_variables(ctx);
    }
    Ok(())
}

fn write_variables(ctx: &mut Ctx<'_>, host: &Host) {
    let variables = masked_variables(host, &CancellationToken::new());
    ctx.ok_step();
    ctx.line(&format!(
        "{} variables; values that look secret are masked",
        variables.len()
    ));
    for variable in variables {
        ctx.line(&format!("{}={}", variable.name, variable.value));
    }
}

/// The user's persistent variables on Windows, which are the ones to restore.
fn user_variables(ctx: &mut Ctx<'_>) {
    let script = "[Environment]::GetEnvironmentVariables('User').GetEnumerator() | \
        ForEach-Object { \"$($_.Key)=$($_.Value)\" }";
    ctx.heading("User variables (the ones to restore)");
    let Some(text) = ctx.ps_data(script) else {
        ctx.note("could not read the user variables");
        return;
    };
    let host = Host::from_variables(parse_pairs(&text));
    for variable in masked_variables(&host, &CancellationToken::new()) {
        ctx.line(&format!("{}={}", variable.name, variable.value));
    }
}

pub(super) fn parse_pairs(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .map(|(name, value)| (name.to_string(), value.trim_end().to_string()))
        .collect()
}

pub(crate) fn path_entries(ctx: &mut Ctx<'_>) -> SectionResult {
    ctx.ok_step();
    if ctx.os() == Os::Windows {
        for scope in ["Machine", "User"] {
            ctx.heading(scope);
            let script = format!(
                "[Environment]::GetEnvironmentVariable('Path','{scope}') -split ';' | Where-Object {{ $_ }}"
            );
            match ctx.ps_data(&script) {
                Some(text) => list_entries(ctx, &text),
                None => ctx.note("could not be read"),
            }
        }
    } else {
        ctx.heading("PATH of this process");
        let value = std::env::var("PATH").unwrap_or_default();
        list_entries(ctx, &value.split(':').collect::<Vec<_>>().join("\n"));
    }
    Ok(())
}

fn list_entries(ctx: &mut Ctx<'_>, text: &str) {
    let mut seen: Vec<&str> = Vec::new();
    for entry in text.lines().map(str::trim).filter(|e| !e.is_empty()) {
        let exists = std::path::Path::new(entry).exists();
        let duplicate = seen.contains(&entry);
        seen.push(entry);
        ctx.line(&format!(
            "{}{}{}",
            mask_text(entry),
            if exists { "" } else { "   (missing)" },
            if duplicate { "   (duplicate)" } else { "" }
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_looking_variables_are_masked_and_ordinary_ones_are_not() {
        use crate::ctx::tests::Fixture;
        use std::time::Duration;

        let fixture = Fixture::new(false);
        let env = fixture.env();
        let mut ctx = Ctx::new(&env, &fixture.cancel, Duration::from_secs(5));
        let host = Host::from_variables([
            ("GITHUB_TOKEN", "ghp_1234567890abcdefghijklmnopqrstuvwxyz"),
            ("DB_PASSWORD", "correct-horse-battery"),
            ("EDITOR", "vim"),
        ]);

        write_variables(&mut ctx, &host);

        let text = ctx.harvest().text;
        assert!(!text.contains("ghp_1234567890"), "{text}");
        assert!(!text.contains("correct-horse-battery"), "{text}");
        assert!(text.contains("EDITOR=vim"), "{text}");
        assert!(text.contains("GITHUB_TOKEN=<REDACTED>"), "{text}");
    }

    #[test]
    fn user_variables_are_split_at_the_first_equals_sign() {
        let pairs = parse_pairs("A=1\nTOKEN=a=b\nbroken\n");
        assert_eq!(
            pairs,
            [("A".into(), "1".into()), ("TOKEN".into(), "a=b".into())]
        );
    }
}
