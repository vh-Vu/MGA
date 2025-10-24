const { dialog, webview, window: tauriWindow} = window.__TAURI__;
const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
//import { getCurrentWebview } from "@tauri-apps/api/webview";

const dropZone = document.getElementById("drop-zone");

console.log("Dialog:", dialog);
console.log("Webview:", webview);

document.getElementById('select-btn').onclick = async () => {
  const status = document.getElementById('status');
  status.textContent = 'Đang mở...';

  try {
    const file = await dialog.open({
      multiple: false,
      filters: [{ name: 'Audio', extensions: ['mp3', 'flac', 'wav'] }]
    });

    if (!file) {
      status.textContent = 'Đã hủy.';
      return;
    }

    console.log('FULL PATH:', file);
    await invoke('play_audio', { path: file });
    status.textContent = `Phát: ${file.split(/[\\/]/).pop()}`;
  } catch (err) {
    status.textContent = `Lỗi: ${err}`;
    console.error(err);
  }
};




const status = document.getElementById("status");

// Hàm xử lý khi file được thả vào dropZone
function handleFileDrop(paths) {
  if (paths.length === 0) return;

  const filePath = paths[0]; // Lấy file đầu tiên từ mảng
  console.log("Dropped file path:", filePath);
  status.textContent = 'Đang xử lý file...';
  
  invoke("play_audio", { path: filePath })
    .then(() => {
      console.log("▶️ Playing:", filePath);
      status.textContent = `Phát: ${filePath.split(/[\\/]/).pop()}`;
    })
    .catch((err) => {
      console.error("❌ Failed to play:", err);
      status.textContent = `Lỗi: ${err}`;
    });
}

// Hàm lắng nghe và xử lý sự kiện kéo thả từ Tauri
async function setupDropzoneListener() {
  const currentWebview = webview.getCurrentWebview();

  currentWebview.onDragDropEvent((event) => {
    // Lấy tọa độ của con trỏ chuột
    const { x, y } = event.payload.position;

    // Kiểm tra xem con trỏ có đang ở trên dropZone không
    const targetElement = document.elementFromPoint(x, y);
    const isInDropZone = targetElement && targetElement.closest('#drop-zone');

    switch (event.payload.type) {
      case 'enter':
        if (isInDropZone) {
          dropZone.classList.add("dragover");
        }
        break;
      case 'leave':
        if (isInDropZone) {
          dropZone.classList.remove("dragover");
        }
        break;
      case 'drop':
        if (isInDropZone) {
          handleFileDrop(event.payload.paths); // Gọi hàm xử lý file
        }
        dropZone.classList.remove("dragover");
        break;
    }
  });

  // Ngăn trình duyệt mở file khi kéo thả vào cửa sổ
  window.addEventListener("dragover", (e) => e.preventDefault());
  window.addEventListener("drop", (e) => e.preventDefault());
}

window.addEventListener("DOMContentLoaded", () => {
  setupDropzoneListener();
});