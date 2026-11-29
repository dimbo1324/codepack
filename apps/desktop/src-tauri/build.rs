fn main() {
    give_integration_tests_the_common_controls_manifest();
    tauri_build::build();
}

/// `tauri_build` embeds the application manifest into the binary only. A test that builds
/// a Tauri app links code importing version 6 of the common controls, and without that
/// dependency declared Windows refuses to start it (`STATUS_ENTRYPOINT_NOT_FOUND`).
fn give_integration_tests_the_common_controls_manifest() {
    let target = |name: &str| std::env::var(name).unwrap_or_default();
    if target("CARGO_CFG_TARGET_OS") != "windows" || target("CARGO_CFG_TARGET_ENV") != "msvc" {
        return;
    }
    println!("cargo:rustc-link-arg-tests=/MANIFEST:EMBED");
    println!(
        "cargo:rustc-link-arg-tests=/MANIFESTDEPENDENCY:type='win32' \
         name='Microsoft.Windows.Common-Controls' version='6.0.0.0' \
         processorArchitecture='*' publicKeyToken='6595b64144ccf1df' language='*'"
    );
}
