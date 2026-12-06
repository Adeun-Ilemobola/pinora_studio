fn main() {
    let attributes = tauri_build::Attributes::new();
    #[cfg(windows)]
    let attributes =
        attributes.windows_attributes(tauri_build::WindowsAttributes::new_without_app_manifest());
    tauri_build::try_build(attributes).expect("Tauri build metadata failed");
    // Apply the same Common Controls v6 manifest to the app and Rust test harness.
    // Otherwise dialog imports can fail before native unit tests begin.
    #[cfg(windows)]
    {
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg=/MANIFESTINPUT:{}",
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("common-controls.manifest")
                .display()
        );
        println!("cargo:rerun-if-changed=common-controls.manifest");
    }
}
