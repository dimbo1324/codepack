//! Negative tests for the shapes the previous line reader could not see.
//!
//! The check existed and was green while an HTTP client could sit in the graph, so
//! these assert the *refusal* rather than the acceptance: a gate nobody has tried to
//! walk past is a gate nobody knows the width of.

use super::*;

/// The exact bypass: a dependency declared as its own table.
#[test]
fn a_dependency_declared_as_its_own_table_is_seen() {
    let manifest = r#"
[package]
name = "homedeck-scanner"

[dependencies.reqwest]
version = "0.12"
features = ["json"]
"#;
    let names = declared_dependencies(manifest);
    assert!(names.contains(&"reqwest".to_string()), "{names:?}");
    assert!(
        !names.contains(&"version".to_string()),
        "the table's own keys must not be mistaken for dependencies: {names:?}"
    );
}

#[test]
fn a_platform_specific_dependency_is_seen() {
    let manifest = r#"
[package]
name = "homedeck-core"

[target.'cfg(windows)'.dependencies]
reqwest = "0.12"

[target.'cfg(unix)'.dependencies.hyper]
version = "1"
"#;
    let names = declared_dependencies(manifest);
    assert!(names.contains(&"reqwest".to_string()), "{names:?}");
    assert!(names.contains(&"hyper".to_string()), "{names:?}");
}

#[test]
fn dev_and_build_dependencies_are_seen_too() {
    let manifest = r#"
[package]
name = "homedeck-tokens"

[dev-dependencies]
reqwest = "0.12"

[build-dependencies.curl]
version = "0.4"
"#;
    let names = declared_dependencies(manifest);
    assert!(names.contains(&"reqwest".to_string()), "{names:?}");
    assert!(names.contains(&"curl".to_string()), "{names:?}");
}

#[test]
fn the_plain_inline_form_still_works() {
    let manifest = r#"
[package]
name = "homedeck-diff"

[dependencies]
serde = { version = "1", features = ["derive"] }
git2 = "0.19"
"#;
    let mut names = declared_dependencies(manifest);
    names.sort();
    assert_eq!(names, vec!["git2".to_string(), "serde".to_string()]);
}

/// The package's identity decides whether the whole check is skipped, so it must come
/// from the manifest rather than from the directory it happens to sit in.
#[test]
fn the_package_name_comes_from_the_manifest() {
    let manifest = "[package]\nname = \"homedeck-ai\"\nversion = \"1.0.0\"\n";
    assert_eq!(package_name(manifest).as_deref(), Some("homedeck-ai"));
    assert_eq!(package_name("not a manifest"), None);
    assert_eq!(package_name("[package]\nversion = \"1\"\n"), None);
}

/// A duplicate in a list of security rules means nobody has read it as data.
#[test]
fn the_network_crate_list_has_no_duplicates() {
    let unique: std::collections::BTreeSet<&&str> = NETWORK_CRATES.iter().collect();
    assert_eq!(
        unique.len(),
        NETWORK_CRATES.len(),
        "duplicate entries in NETWORK_CRATES: {NETWORK_CRATES:?}"
    );
}

/// The real workspace is walked from `workspace.members`, so every member is covered
/// and the count is not a hard-coded assumption about the layout.
#[test]
fn every_workspace_member_is_checked() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(std::path::Path::parent)
        .expect("xtask lives two levels below the workspace root");

    let manifests = workspace_manifests(root).expect("the workspace lists members");
    let names: Vec<String> = manifests
        .iter()
        .filter_map(|path| std::fs::read_to_string(path).ok())
        .filter_map(|text| package_name(&text))
        .collect();

    for expected in [
        "homedeck-core",
        "homedeck-security",
        "homedeck-desktop",
        "homedeck-ai-api",
        "xtask",
    ] {
        assert!(
            names.iter().any(|name| name == expected),
            "{expected} was not among the checked manifests: {names:?}"
        );
    }
}
