use crate::core::engine::engine::AudioEngine;
use std::process::{Child, Command};
use std::io::Write;
use std::path::PathBuf;

// Cần cho cờ CREATE_NO_WINDOW trên Windows
#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
const CREATE_NO_WINDOW: u32 = 0x08000000;

// ----------------------------------------------------------------------
// LOGIC ĐA NỀN TẢNG CHO IPC SOCKET PATH
// ----------------------------------------------------------------------

// Định nghĩa một hằng số chỉ chứa tên socket (vì đường dẫn khác nhau)
const MPV_SOCKET_NAME: &str = "mga-mpv-socket"; 

// Hàm đa nền tảng để lấy đường dẫn socket/pipe
fn get_ipc_socket_path() -> String {
    if cfg!(target_os = "windows") {
        // Trên Windows, dùng Named Pipe
        // LƯU Ý: MPV CLI có thể cần Named Pipe được định dạng đặc biệt
        format!(r"\\.\pipe\{}", MPV_SOCKET_NAME)
    } else {
        // Trên Linux/macOS, dùng Unix Domain Socket trong thư mục tạm
        let mut path = PathBuf::from("/tmp");
        path.push(MPV_SOCKET_NAME);
        path.to_str().unwrap_or("/tmp/mga-mpv-socket").to_string()
    }
}

// ----------------------------------------------------------------------
// STRUCT VÀ IMPLEMENTATION
// ----------------------------------------------------------------------

pub struct MpvEngine {
    process: Option<Child>,
    ipc_path: String,
}

impl MpvEngine {
    pub fn new() -> Self {
        Self { 
            process: None,
            ipc_path: get_ipc_socket_path(), // Khởi tạo đường dẫn đa nền tảng
        }
    }

    // Hàm phụ trợ đa nền tảng để gửi lệnh JSON tới MPV
    fn send_ipc_command(&self, command_json: &str) -> Result<(), String> {
        #[cfg(unix)]
        {
            use std::os::unix::net::UnixStream;
            let mut stream = UnixStream::connect(&self.ipc_path)
                .map_err(|e| format!("Failed to connect to Unix Socket ({}): {}", self.ipc_path, e))?;

            stream.write_all(command_json.as_bytes())
                .map_err(|e| format!("Failed to send command to Unix Socket: {}", e))?;
        }

        #[cfg(windows)]
        {
            // Windows: Cần sử dụng thư viện riêng cho NamedPipe IPC
            return Err("Windows Named Pipe IPC requires 'interprocess' crate or similar advanced logic.".into());
        }

        #[cfg(not(any(unix, windows)))]
        {
            return Err("IPC is only supported on Unix and Windows targets.".into());
        }
        
        Ok(())
    }
}

impl AudioEngine for MpvEngine {
    fn play(&mut self, path: &str) -> Result<(), String> {
        // 1. Dừng process cũ nếu có
        if let Some(mut old_process) = self.process.take() {
            let _ = old_process.kill();
        }

        // 2. Khởi tạo lệnh MPV
        let mut command = Command::new("mpv");

        command
            .arg("--no-video")
            .arg("--really-quiet")
            .arg("--no-terminal")
            // Dùng đường dẫn IPC đã được xác định đa nền tảng
            .arg(format!("--input-ipc-server={}", self.ipc_path)) 
            .arg(path);

        // 3. THIẾT LẬP CỜ ẨN CỬA SỔ TRÊN WINDOWS
        #[cfg(target_os = "windows")]
        {
            // Thiết lập cờ để đảm bảo không có cửa sổ console nào được tạo ra
            command.creation_flags(CREATE_NO_WINDOW);
        }

        // 4. Spawn tiến trình
        let child = command
            .spawn()
            .map_err(|e| format!("Failed to start MPV: {}", e))?;

        self.process = Some(child);
        Ok(())
    }

    fn pause(&mut self) -> Result<(), String> {
        // Lệnh JSON để chuyển đổi trạng thái Pause/Resume
        let command = r#"{"command": ["cycle", "pause"]}"#; 
        
        // Gửi lệnh qua IPC socket
        self.send_ipc_command(&format!("{}\n", command))
    }

    fn stop(&mut self) -> Result<(), String> {
        // 1. Gửi lệnh "stop" qua IPC (dừng phát nhạc)
        let command_stop = r#"{"command": ["stop"]}"#;
        // Chúng ta bỏ qua lỗi ở đây vì tiến trình sắp bị kill
        let _ = self.send_ipc_command(&format!("{}\n", command_stop));
        
        // 2. Kill tiến trình MPV
        if let Some(mut child) = self.process.take() {
            let _ = child.kill();
            let _ = child.wait(); // Chờ tiến trình kết thúc
            Ok(())
        } else {
            Err("MPV process not running.".into())
        }
    }
}
