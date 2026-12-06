// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--studio-worker") {
        std::process::exit(pinora_studio_lib::services::jobs::worker_main());
    }
    pinora_studio_lib::run()
}
