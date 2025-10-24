// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// use mga_lib::core::engine::engine::AudioEngine; // trait chứa play()
// use mga_lib::core::engine::r#impl::mpv_engine::MpvEngine; // struct implement trait

fn main() {
    mga_lib::run()
    // let mut engine = MpvEngine::new();
    // engine.play("/mnt/nvme0n1p6/Audio/alan - 阿蘭/Chinese Single/01. 回望.flac").unwrap();
}
