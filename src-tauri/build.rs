fn main() {
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "now_playing",
            "get_now_playing",
            "control",
            "show_main",
            "hide_mini",
        ]),
    ))
    .expect("failed to run tauri build script");
}
