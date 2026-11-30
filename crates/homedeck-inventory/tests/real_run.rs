//! A small subset of the real sections, run on whatever OS this is, into a temporary
//! folder: what the engine, the OS collectors and the files on disk do together.

use std::fs;
use std::path::Path;

use homedeck_core::CancellationToken;
use homedeck_inventory::{InventoryOptions, Status};

fn files(root: &Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(directory).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else {
                found.push(path);
            }
        }
    }
    found
}

#[test]
fn a_subset_of_real_sections_writes_a_complete_result_folder() {
    let out = tempfile::tempdir().unwrap();
    let options = InventoryOptions {
        destination: Some(out.path().to_path_buf()),
        sections: [
            "system_info",
            "path_entries",
            "environment_variables",
            "hosts_file",
        ]
        .map(String::from)
        .to_vec(),
        ..InventoryOptions::default()
    };
    let report = homedeck_inventory::run(&options, &CancellationToken::new(), &|_| {}).unwrap();

    assert_eq!(report.sections.len(), 4);
    let folder = Path::new(&report.folder);
    for section in &report.sections {
        assert!(folder.join(&section.file).is_file(), "{}", section.file);
        assert!(
            !matches!(section.status, Status::Cancelled | Status::Unavailable),
            "{}: {:?}",
            section.id,
            section.status
        );
    }
    let path_section = report
        .sections
        .iter()
        .find(|section| section.id == "path_entries")
        .expect("the section ran");
    assert_eq!(path_section.status, Status::Ok);

    for name in [
        "README.txt",
        "Summary.txt",
        "Full_Report.txt",
        "Combined_Report.txt",
        "report.json",
    ] {
        assert!(folder.join(name).is_file(), "{name}");
    }
    assert!(
        !folder.join("SECRETS").exists(),
        "no secrets were asked for"
    );

    let json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(folder.join("report.json")).unwrap()).unwrap();
    assert_eq!(json["schema_version"], 1);
    assert!(json["started_at"].as_str().unwrap().ends_with('Z'));
    assert!(report.total_bytes > 0);
    assert!(files(folder).len() >= 9);
}

#[test]
fn the_environment_section_masks_a_secret_looking_variable_of_this_process() {
    // The process environment cannot be changed from a test, so this checks the whole
    // report for the one place a real secret could be: whatever this machine has set.
    let out = tempfile::tempdir().unwrap();
    let options = InventoryOptions {
        destination: Some(out.path().to_path_buf()),
        sections: vec!["environment_variables".to_string()],
        ..InventoryOptions::default()
    };
    let report = homedeck_inventory::run(&options, &CancellationToken::new(), &|_| {}).unwrap();
    let text =
        fs::read_to_string(Path::new(&report.folder).join(&report.sections[0].file)).unwrap();

    for (name, value) in std::env::vars() {
        let upper = name.to_uppercase();
        let looks_secret = ["TOKEN", "SECRET", "PASSWORD", "API_KEY"]
            .iter()
            .any(|word| upper.contains(word));
        if looks_secret && value.len() > 8 {
            assert!(
                !text.contains(&value),
                "the value of {name} reached the report"
            );
        }
    }
}
