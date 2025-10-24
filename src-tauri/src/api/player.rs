use crate::core::engine::engine::AudioEngine;
use crate::core::engine::r#impl::mpv_engine::MpvEngine;
use crate::core::models::Metadata;
use std::sync::{Arc, Mutex};

/// Tạo engine toàn cục (có thể được chia sẻ giữa nhiều lệnh)
lazy_static::lazy_static! {
    static ref ENGINE: Arc<Mutex<MpvEngine>> = Arc::new(Mutex::new(MpvEngine::new()));
}

/// Play một file nhạc
#[tauri::command]
pub fn play_audio(path: String) -> Result<(), String> {
    // let mut engine = ENGINE.lock().unwrap();
    // engine.play(&path)
    // engine.play("/mnt/nvme0n1p6/Audio/alan - 阿蘭/Chinese Single/01. 回望.flac").unwrap();
    println!("play_audio invoked with path: {}", path); // debug
    let mut engine = ENGINE.lock().unwrap();

    match engine.play(&path) {
        Ok(_) => {
            println!("MPV started successfully!");
            Ok(())
        }
        Err(e) => {
            eprintln!("Error starting MPV: {}", e);
            Err(e)
        }
    }
}


