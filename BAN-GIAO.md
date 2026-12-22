# Bàn giao Markdown Tabs (Handover)

Cập nhật lần cuối: **2026-12-22**.

## Hiện trạng
- **Bản mới nhất: v1.0.0 (Rust native)** — đã hoàn tất trọn vẹn lộ trình 3 chặng (`v0.8.0 → v0.9.0 → v1.0.0`) và kiểm thử thực tế ngày 2026-12-22.
- **Phân tách lưu trữ:**
  - Build, runtime chạy thử, log, ảnh chụp, tệp xuất test: **`D:\dev\Markdown Tabs\`** (`target\`, `runtime\MarkdownTabs.exe`, `test-out\`, `screenshots\`, `logs\`).
  - Mã git: `01_REPO_GITHUB\` (`origin`: `https://github.com/datbi201/Markdown-tab.git`).
  - Gói phát hành: `03_ONEDRIVE_BACKUP\releases\MarkdownTabs-Rust_v1.0.0.zip`.
  - Sao lưu mã nguồn cũ: `legacy_versions\MarkdownTabs_Rust_v0.7.10_src` (`23/23`), `v0.8.0_src` (`23/23`), `v0.9.0_src` (`25/25`).
- **Tổng hợp tính năng chính của v1.0.0:**
  - **Nền tảng v0.8.0:** lưu lịch sử tab (`30` tệp), khôi phục phiên ghép file Explorer, lưu riêng `view type` (`edit`/`preview`/`split`) & `math_mode` (`mathtype`/`latex`) cho từng tệp; font toán serif `Cambria Math` + nút chuyển `MathType ⇄ LaTeX` (`Alt+M`); GUI 2 tầng mới (nhãn Xuất, 3 theme Sáng/Giấy ấm/Tối, Font đọc, 3 mức độ rộng trang, Undo/Redo 100 bước); Mục lục tự sáng + thu/mở nhánh; Bảng lệnh nhanh (`↑`/`↓`/`Enter`, `@`, `:`, không dấu).
  - **Nền tảng v0.9.0:** `syntax.rs` (tô màu cú pháp 8 nhóm ngôn ngữ) & `workspace.rs` (Callout 5 loại đồng bộ Xem trước/HTML/DOCX, dán ảnh `Ctrl+V` vào `assets/`, dán bảng Excel/Word → Markdown, bảng ký hiệu `Ω` 3 tab có Đơn vị kỹ thuật ăn mòn, menu chỉnh bảng, soạn thảo thông minh, tick ô công việc, Lightbox ảnh, cây thư mục đa cấp + tìm xuyên thư mục, kéo thả/ghim tab, đổi tên tệp).
  - **Mới trong v1.0.0:** hộp thoại **Tùy chọn xuất Word (`.docx`)** (2 preset, A4/Letter, dọc/ngang, font, cỡ chữ, giãn dòng, lề, đánh số đề mục `1., 1.1.`, TOC tự động, Header/Footer + `Trang X / Y`), **Xuất PDF sạch** trực tiếp qua Edge/Chrome headless (`--no-pdf-header-footer`, dự phòng mở trình duyệt), **HTML độc lập nâng cao** (Mục lục nổi bên trái, 3 theme, nút `MathType ⇄ LaTeX`, nút `Sao chép` khối mã), **Xuất hàng loạt (`Lô…`)** nhiều tab / cả thư mục ra DOCX/HTML/PDF, dọn sạch cảnh báo `f32` (`58 → 3` cảnh báo test).
- **Bằng chứng kiểm thử thực tế:**
  - `cargo test --release`: **53/53 bài đạt** (`1.48s`, `D:\dev\Markdown Tabs\logs\test-v1.0.0.log`).
  - `Test-Xuat-file_v1.0.0.docx` kiểm bằng **Word COM thật**: `4` trang, `3` bảng, `9` `InlineShapes`, `22` `OMaths`.
  - `Test-Xuat-file_v1.0.0.html` kiểm bằng **Edge thật** (`D:\dev\Markdown Tabs\screenshots\html-v1.0.0.png`): Mục lục nổi, nút `MathType`, `Giao diện`, `In / PDF`, ảnh nhúng, bảng, công thức.
  - `Test-v1.0.0-Clean.pdf`: **`45.099` bytes**, header `%PDF-` hợp lệ (tạo trực tiếp qua Edge headless).
  - `MarkdownTabs.exe`: `14.115.840` bytes tại `D:\dev\Markdown Tabs\runtime\MarkdownTabs.exe`.
- **Bộ tài liệu đầy đủ:**
  - Changelog v1.0.0: `docs/GHI-CHU-v1.0.0.md` (kèm `v0.9.0`, `v0.8.0`)
  - Cấu trúc dự án: `docs/CAU-TRUC-DU-AN.md`
  - Nhật ký phát triển: `docs/NHAT-KY-PHAT-TRIEN.md`
  - Thiết kế gốc v0.8–v1.0: `docs/DE-XUAT-CAI-TIEN-v0.8-v1.0.md`
  - Demo tham chiếu: `docs/demo-v0.8.0.html`

## Việc còn lại / hướng phát triển tương lai (nếu cần)
1. **Nghiệm thu trực quan trên Windows thật:** đóng bản cũ đang chạy, cài đặt từ `03_ONEDRIVE_BACKUP\releases\MarkdownTabs-Rust_v1.0.0.zip` (hoặc chạy thẳng `D:\dev\Markdown Tabs\runtime\MarkdownTabs.exe`) để kiểm tra thực tế toàn bộ hộp thoại và luồng làm việc.
2. **Hạng mục đã tạm hoãn** (mở rộng sau `v1.0.0` nếu người dùng có nhu cầu): sơ đồ Mermaid, hiển thị thẻ YAML Frontmatter, chọn tệp mẫu `.docx` template riêng của công ty.
