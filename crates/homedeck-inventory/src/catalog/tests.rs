use std::collections::HashSet;

use super::*;

fn missing(os: Os) -> Vec<&'static str> {
    for_os(os)
        .iter()
        .filter(|d| d.imp.is_none())
        .map(|d| d.id)
        .collect()
}

#[test]
fn every_id_is_unique_and_named() {
    let mut seen = HashSet::new();
    for meta in META {
        assert!(seen.insert(meta.id), "duplicate id {}", meta.id);
        assert!(!meta.title.is_empty());
        assert!(
            meta.timeout_secs >= 30,
            "{} has a very short budget",
            meta.id
        );
        assert!(
            meta.id.chars().all(|c| c.is_ascii_lowercase() || c == '_'),
            "{} is not a plain id",
            meta.id
        );
    }
}

#[test]
fn windows_covers_every_section_so_a_mistyped_id_shows_up_here() {
    assert_eq!(missing(Os::Windows), Vec::<&str>::new());
}

#[test]
fn what_macos_and_linux_lack_is_exactly_what_has_no_equivalent() {
    let windows_only = [
        "activation",
        "remote_desktop",
        "drivers_backup",
        "energy_reports",
        "office",
        "visual_studio",
        "wsl",
        "registry_backup",
        "system_features",
    ];
    let mut mac = missing(Os::Macos);
    let mut linux = missing(Os::Linux);
    mac.sort_unstable();
    linux.sort_unstable();

    let mut expected_mac: Vec<&str> = windows_only.to_vec();
    expected_mac.push("device_errors");
    expected_mac.sort_unstable();
    let mut expected_linux: Vec<&str> = windows_only.to_vec();
    expected_linux.extend(["credential_manager", "group_policy"]);
    expected_linux.sort_unstable();

    assert_eq!(mac, expected_mac);
    assert_eq!(linux, expected_linux);
}

#[test]
fn every_unavailable_section_has_a_specific_reason_or_the_generic_one() {
    for os in [Os::Macos, Os::Linux] {
        for def in for_os(os).iter().filter(|d| d.imp.is_none()) {
            assert!(def.unavailable.ends_with('.'), "{}", def.id);
        }
    }
}

#[test]
fn sections_that_read_secrets_are_not_marked_as_needing_nothing_by_accident() {
    let windows = for_os(Os::Windows);
    let need = |id: &str| {
        windows
            .iter()
            .find(|d| d.id == id)
            .unwrap()
            .imp
            .unwrap()
            .admin()
    };
    assert_eq!(need("drivers_backup"), AdminNeed::Required);
    assert_eq!(need("system_features"), AdminNeed::Required);
    assert_eq!(need("encryption"), AdminNeed::Partial);
    assert_eq!(need("cpu"), AdminNeed::No);
}
