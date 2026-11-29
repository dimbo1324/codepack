use std::collections::HashSet;

use super::*;

/// The denylist is part of the mechanism that holds invariant I1; a duplicate is a sign
/// the list was not read as data.
#[test]
fn the_network_crate_list_names_each_crate_once() {
    let unique: HashSet<&&str> = NETWORK_CRATES.iter().collect();
    assert_eq!(
        unique.len(),
        NETWORK_CRATES.len(),
        "a crate is listed twice in NETWORK_CRATES"
    );
}

/// And the list is not empty, so the check above cannot pass vacuously.
#[test]
fn the_network_crate_list_is_not_empty() {
    assert!(NETWORK_CRATES.len() > 5, "{NETWORK_CRATES:?}");
    assert!(
        NETWORK_CRATES.contains(&"ureq"),
        "the one we ship must be listed"
    );
}
