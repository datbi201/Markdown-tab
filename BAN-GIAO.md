# Bàn giao Markdown Tabs (Handover)

Cập nhật lần cuối: **2026-12-22**.

## Hiện trạng
- **Bản mới nhất: v0.8.0 (Rust native)**, build & kiểm thử ngày 2026-12-22.
- **Vị trí lưu trữ mới (từ v0.8.0):**
  - Build, runtime chạy thử, log, ảnh chụp, tệp xuất test: **`D:\dev\Markdown Tabs\`** (`target\`, `runtime\`, `test-out\`, `screenshots\`, `logs\`).
  - Mã git: `01_REPO_GITHUB\` (`origin`: `https://github.com/datbi201/Markdown-tab.git`).
  - Gói phát hành: `03_ONEDRIVE_BACKUP\releases\MarkdownTabs-Rust_v0.8.0.zip`.
  - Sao lưu bản cũ v0.7.10: `03_ONEDRIVE_BACKUP\legacy_versions\MarkdownTabs_Rust_v0.7.10_src` (23/23 tệp).
- **Tính năng & sửa lỗi chính trong v0.8.0:**
  1. **Lưu lịch sử tab & `view type` riêng cho từng tệp (`session.json`):** tự khôi phục các tab cũ khi mở lại (ghép thêm tệp mở từ Explorer thay vì ghi đè); lưu lịch sử tab đã đóng giữa các phiên (`closed`, tối đa **30** tệp, `Ctrl+Shift+T`); lưu riêng `view` (`edit`/`preview`/`split`) và `math_mode` (`mathtype`/`latex`) cho từng tệp; nhớ tab đang mở, vị trí/kích thước cửa sổ, độ rộng Mục lục/Chia đôi, giao diện, font đọc, độ rộng trang (tương thích ngược JSON v0.7.x).
  2. **Công thức chuẩn MathType + nút chuyển `MathType ⇄ LaTeX`:** nạp động `Cambria Math` trên Windows (dự phòng `DejaVuMathTeXGyre` / `DejaVuSans`); căn giữa đa dòng `\\`; nút chuyển toàn cục trên thanh công cụ, thanh trạng thái, Bảng lệnh nhanh (`Alt+M`) và chuyển nhanh riêng từng công thức khi rê chuột / bấm.
  3. **Giao diện 2 tầng hiện đại (theo `docs/demo-v0.8.0.html`):** nhóm Xuất có nhãn ngắn + nhấn màu xanh (`Word`, `PDF`, `MD`, `HTML`, `In`), nhóm Toán & Chèn nhấn xanh lá (`Bảng`, `$x$`, `$$`, `Σ ▾`, `MathType`/`LaTeX`), Hoàn tác/Làm lại (`↶`/`↷` nhiều bước tối đa 100 bước), 3 giao diện **Sáng / Giấy ấm (Sepia) / Tối**, chọn **Font đọc** (`Inter` / `Segoe UI` / `Times New Roman`), 3 mức **Độ rộng trang** (`Gọn` / `Vừa` / `Rộng`), đo độ rộng động cụm nút phải thanh tiêu đề.
  4. **Mục lục nâng cấp:** tự tô sáng mục đang đọc khi cuộn & thu gọn/mở rộng nhánh H1–H6.
  5. **Bảng lệnh nhanh (`Ctrl+Shift+P`):** sửa xung đột với `Ctrl+P`, tự đặt con trỏ, hỗ trợ `↑`/`↓`/`Enter`, tìm không dấu tiếng Việt, `@` nhảy tiêu đề, `:` nhảy dòng, chuyển tab.
  6. **Sửa lỗi gốc:** bảo vệ `$` tiền tệ khi xuất HTML/PDF (B2), bỏ ép bẻ chữ giữa từ ở khối mã + thêm nút `Ngắt dòng: Bật/Tắt` (B3), sửa `disp && false` trong `render_spans` (B4), cảnh báo giữ tab chưa lưu khi đóng các tab khác (B9).
- **Bằng chứng kiểm thử thực tế:**
  - `cargo test --release`: **43/43 bài đạt** (`D:\dev\Markdown Tabs\logs\test-v0.8.0-final.log`).
  - Xuất `mau-thu/Test-Xuat-file_v0.6.md` → `Test-Xuat-file_v0.8.0.docx` kiểm bằng **Word COM thật**: `5` trang, `3` bảng, `9` ảnh (`InlineShapes`), `22` `OMaths`.
  - `Test-Xuat-file_v0.8.0.html` kiểm bằng **Edge thật**: `22` `<math>`, `3` bảng, `8` ảnh `data:image/`.
- **Bộ tài liệu đầy đủ:**
  - Changelog: `docs/GHI-CHU-v0.8.0.md`
  - Cấu trúc dự án: `docs/CAU-TRUC-DU-AN.md`
  - Nhật ký phát triển: `docs/NHAT-KY-PHAT-TRIEN.md`
  - Thiết kế v0.8–v1.0: `docs/DE-XUAT-CAI-TIEN-v0.8-v1.0.md`
  - Demo tham chiếu: `docs/demo-v0.8.0.html`

## Việc đang chờ (cho lượt tiếp theo)
1. **Nghiệm thu trực quan trên Windows thật:** đóng bản cũ đang cài tại `C:\Users\Admin\AppData\Local\Programs\Markdown Tabs\MarkdownTabs.exe` và mở `D:\dev\Markdown Tabs\runtime\MarkdownTabs.exe` (hoặc cài từ gói zip `v0.8.0`) để kiểm tra trực quan giao diện Sáng/Giấy ấm/Tối, công thức `Cambria Math`, chuyển `MathType ⇄ LaTeX`, và đóng/mở lại kiểm tra `view type` từng tệp.
2. **Dọn cảnh báo biên dịch cũ:** còn cảnh báo `float_literal_f32_fallback` (`1.0` → `1.0_f32`) của bản Rust 1.97.1 (không ảnh hưởng chức năng, nên dọn ở chặng `v0.9.0` khi tách module).
3. **Chặng tiếp theo (`v0.9.0`):** theo `docs/DE-XUAT-CAI-TIEN-v0.8-v1.0.md` — tách dần `main.rs`, dán ảnh `Ctrl+V` vào `assets/`, dán bảng Excel/Word → Markdown, bảng ký hiệu `Ω`, soạn thảo thông minh, Callout (`NOTE`/`TIP`/`WARNING`/`CAUTION`), tô màu cú pháp khối mã, tick ô công việc trên Xem trước, Lightbox phóng to ảnh, cây thư mục đa cấp + tìm xuyên tệp, kéo thả & ghim tab.
