//! The project tree at the top of the document.

use std::collections::BTreeMap;

use super::options::SingleFileFormat;
use super::render::{fence_for, text_banner};

const BRANCH: &str = "├── ";
const LAST_BRANCH: &str = "└── ";
const PIPE: &str = "│   ";
const BLANK: &str = "    ";

const MARKDOWN_HEADING: &str = "## Project tree";
const TEXT_HEADING: &str = "PROJECT TREE";

/// Entries keyed by `(lowercased name, name)`, so the order ignores case and stays
/// deterministic.
#[derive(Default)]
struct Folder {
    folders: BTreeMap<(String, String), Folder>,
    files: BTreeMap<(String, String), ()>,
}

impl Folder {
    fn insert(&mut self, path: &str) {
        let key = |name: &str| (name.to_lowercase(), name.to_string());
        let mut folder = self;
        let mut segments = path.split('/').peekable();
        while let Some(segment) = segments.next() {
            if segments.peek().is_some() {
                folder = folder.folders.entry(key(segment)).or_default();
            } else {
                folder.files.insert(key(segment), ());
            }
        }
    }

    /// Folders first, then files.
    fn write(&self, prefix: &str, out: &mut String) {
        let entries = self
            .folders
            .iter()
            .map(|((_, name), folder)| (name, Some(folder)))
            .chain(self.files.keys().map(|(_, name)| (name, None)));
        let count = self.folders.len() + self.files.len();
        for (index, (name, folder)) in entries.enumerate() {
            let last = index + 1 == count;
            out.push_str(prefix);
            out.push_str(if last { LAST_BRANCH } else { BRANCH });
            push_name(out, name);
            if let Some(folder) = folder {
                out.push_str("/\n");
                let indent = if last { BLANK } else { PIPE };
                folder.write(&format!("{prefix}{indent}"), out);
            } else {
                out.push('\n');
            }
        }
    }
}

/// A line break inside a file name would forge tree lines.
fn push_name(out: &mut String, name: &str) {
    out.extend(name.chars().map(|ch| {
        if ch.is_control() {
            char::REPLACEMENT_CHARACTER
        } else {
            ch
        }
    }));
}

/// The tree section for `paths` (`/`-separated, relative to `root_label`).
pub(super) fn render_tree<'a>(
    format: SingleFileFormat,
    root_label: &str,
    paths: impl IntoIterator<Item = &'a str>,
) -> String {
    let mut root = Folder::default();
    for path in paths {
        root.insert(path);
    }
    let mut tree = String::new();
    push_name(&mut tree, root_label.trim_end_matches(['/', '\\']));
    tree.push_str("/\n");
    root.write("", &mut tree);

    match format {
        SingleFileFormat::Markdown => {
            let fence = fence_for(&tree);
            format!("{MARKDOWN_HEADING}\n\n{fence}text\n{tree}{fence}\n")
        }
        SingleFileFormat::Text => format!("{}{tree}", text_banner(TEXT_HEADING)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_come_first_and_names_sort_ignoring_case() {
        let out = render_tree(
            SingleFileFormat::Markdown,
            "demo",
            [
                "zeta.txt",
                "src/b.rs",
                "README.md",
                "src/A.rs",
                "src/deep/c.rs",
            ],
        );
        assert_eq!(
            out,
            "## Project tree\n\n```text\n\
             demo/\n\
             ├── src/\n\
             │   ├── deep/\n\
             │   │   └── c.rs\n\
             │   ├── A.rs\n\
             │   └── b.rs\n\
             ├── README.md\n\
             └── zeta.txt\n\
             ```\n"
        );
    }

    #[test]
    fn the_text_form_uses_the_same_banner_as_files() {
        let out = render_tree(SingleFileFormat::Text, "demo", ["a.txt"]);
        let rule = "=".repeat(80);
        assert_eq!(
            out,
            format!("{rule}\nPROJECT TREE\n{rule}\ndemo/\n└── a.txt\n")
        );
    }

    #[test]
    fn a_name_cannot_break_out_of_the_fence_or_forge_a_line() {
        let out = render_tree(SingleFileFormat::Markdown, "demo", ["```x", "a\nb"]);
        assert!(out.contains("\n````text\n"), "{out}");
        assert!(out.contains("a\u{fffd}b"), "{out}");
    }

    #[test]
    fn an_empty_selection_still_names_the_project() {
        let out = render_tree(SingleFileFormat::Text, "demo", []);
        assert!(out.ends_with("demo/\n"), "{out}");
    }
}
