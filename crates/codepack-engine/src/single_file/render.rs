//! How one file is laid out in the single-file export.

use std::path::Path;

use super::options::SingleFileFormat;

/// Width of the TXT separator rule.
const TEXT_RULE_WIDTH: usize = 80;
/// The shortest Markdown code fence; a longer one is used when the content itself
/// contains a backtick run this long.
const MIN_FENCE_LEN: usize = 3;

/// Extension → Markdown info string. Only the label of the fence; an unknown extension
/// gets no label rather than a wrong one.
const LANGUAGES: &[(&str, &str)] = &[
    ("rs", "rust"),
    ("ts", "ts"),
    ("tsx", "tsx"),
    ("js", "js"),
    ("jsx", "jsx"),
    ("mjs", "js"),
    ("cjs", "js"),
    ("py", "python"),
    ("go", "go"),
    ("java", "java"),
    ("kt", "kotlin"),
    ("cs", "csharp"),
    ("c", "c"),
    ("h", "c"),
    ("cpp", "cpp"),
    ("hpp", "cpp"),
    ("php", "php"),
    ("rb", "ruby"),
    ("swift", "swift"),
    ("sh", "bash"),
    ("ps1", "powershell"),
    ("sql", "sql"),
    ("html", "html"),
    ("css", "css"),
    ("scss", "scss"),
    ("svelte", "svelte"),
    ("vue", "vue"),
    ("json", "json"),
    ("toml", "toml"),
    ("yaml", "yaml"),
    ("yml", "yaml"),
    ("xml", "xml"),
    ("md", "markdown"),
    ("dockerfile", "dockerfile"),
];

/// One file to render. `extension_source` picks the fence language; `path` is what the
/// reader sees.
pub struct FileBlock<'a> {
    pub path: &'a str,
    pub extension_source: &'a Path,
    pub content: &'a str,
}

/// The Markdown info string for `path`, or `""`.
#[must_use]
pub fn language_for(path: &Path) -> &'static str {
    let key = path
        .extension()
        .or_else(|| path.file_name())
        .map(|value| value.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    LANGUAGES
        .iter()
        .find(|(extension, _)| *extension == key)
        .map_or("", |(_, language)| language)
}

pub(super) fn render_block(format: SingleFileFormat, block: &FileBlock<'_>, first: bool) -> String {
    let body = ensure_trailing_newline(block.content);
    let separator = if first { "" } else { "\n" };
    match format {
        SingleFileFormat::Markdown => {
            let fence = fence_for(block.content);
            let language = language_for(block.extension_source);
            format!(
                "{separator}## {}\n\n{fence}{language}\n{body}{fence}\n",
                code_span(block.path)
            )
        }
        SingleFileFormat::Text => {
            let banner = text_banner(&format!("FILE: {}", block.path));
            format!("{separator}{banner}{body}")
        }
    }
}

/// A Markdown fence no backtick run inside `content` can close.
pub(super) fn fence_for(content: &str) -> String {
    "`".repeat(longest_backtick_run(content).max(MIN_FENCE_LEN - 1) + 1)
}

/// The TXT heading: a title between two rules.
pub(super) fn text_banner(title: &str) -> String {
    let rule = "=".repeat(TEXT_RULE_WIDTH);
    format!("{rule}\n{title}\n{rule}\n")
}

fn ensure_trailing_newline(text: &str) -> String {
    if text.is_empty() || text.ends_with('\n') {
        text.to_string()
    } else {
        format!("{text}\n")
    }
}

fn longest_backtick_run(text: &str) -> usize {
    let mut longest = 0;
    let mut current = 0;
    for ch in text.chars() {
        if ch == '`' {
            current += 1;
            longest = longest.max(current);
        } else {
            current = 0;
        }
    }
    longest
}

/// Inline code for a path, with a delimiter longer than any backtick run inside it.
fn code_span(path: &str) -> String {
    let ticks = "`".repeat(longest_backtick_run(path) + 1);
    if ticks.len() > 1 {
        format!("{ticks} {path} {ticks}")
    } else {
        format!("`{path}`")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block<'a>(path: &'a str, content: &'a str) -> FileBlock<'a> {
        FileBlock {
            path,
            extension_source: Path::new(path),
            content,
        }
    }

    #[test]
    fn markdown_uses_a_labelled_fence() {
        let out = render_block(
            SingleFileFormat::Markdown,
            &block("src/a.rs", "fn a() {}"),
            true,
        );
        assert_eq!(out, "## `src/a.rs`\n\n```rust\nfn a() {}\n```\n");
    }

    #[test]
    fn a_fence_inside_content_gets_a_longer_outer_fence() {
        let out = render_block(
            SingleFileFormat::Markdown,
            &block("README.md", "```\nx\n```"),
            true,
        );
        assert!(out.contains("\n````markdown\n"), "{out}");
        assert!(out.ends_with("````\n"), "{out}");
    }

    #[test]
    fn text_uses_rules_and_a_file_line() {
        let out = render_block(SingleFileFormat::Text, &block("a.txt", "hi"), true);
        let rule = "=".repeat(TEXT_RULE_WIDTH);
        assert_eq!(out, format!("{rule}\nFILE: a.txt\n{rule}\nhi\n"));
    }

    #[test]
    fn later_blocks_are_separated_by_a_blank_line() {
        let out = render_block(SingleFileFormat::Text, &block("a.txt", "hi\n"), false);
        assert!(out.starts_with("\n="));
    }

    #[test]
    fn unknown_extensions_get_no_language() {
        assert_eq!(language_for(Path::new("data.unknownext")), "");
        assert_eq!(language_for(Path::new("Dockerfile")), "dockerfile");
        assert_eq!(language_for(Path::new("x.YML")), "yaml");
    }

    #[test]
    fn a_path_with_a_backtick_stays_one_code_span() {
        assert_eq!(code_span("we`ird"), "`` we`ird ``");
    }
}
