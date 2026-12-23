# Bàn giao Markdown Tabs (Handover)

Cập nhật lần cuối: **2026-12-23**.

## Hiện trạng
- **Bản mới nhất: v1.0.1 (Rust native)** — sửa 3 lỗi hiển thị giao diện từ phản hồi ảnh chụp `v1.0.0` và làm dịu sọc xen kẽ bảng Xem trước (kiểm thử ngày 2026-12-23).
- **Phân tách lưu trữ:**
  - Build, runtime chạy thử, log, ảnh chụp, tệp xuất test: **`D:\dev\Markdown Tabs\`** (`target\`, `runtime\MarkdownTabs.exe`, `test-out\`, `screenshots\`, `logs\`).
  - Mã git: `01_REPO_GITHUB\` (`origin`: `https://github.com/datbi201/Markdown-tab.git`).
  - Gói phát hành: `03_ONEDRIVE_BACKUP\releases\MarkdownTabs-Rust_v1.0.1.zip` (`6.422.797` bytes).
  - Sao lưu mã nguồn cũ: `legacy_versions\MarkdownTabs_Rust_v0.7.10_src` (`23/23`), `v0.8.0_src` (`23/23`), `v0.9.0_src` (`25/25`), `v1.0.0_src` (`26/26`).
- **Tổng hợp tính năng chính của v1.0.1:**
  - **Sửa lỗi giao diện v1.0.1:** (1) Mục lục bên trái giữ chỗ nền (`Shape::Noop`) trước khi vẽ nhãn chữ để không bao giờ che mất chữ, đổi tone dịu `12%`/`22%` + thanh trái `3 px` + chữ tương phản cao; (2) tách rời từng nút Xuất (`Word`, `PDF`, `MD`, `HTML`, `In`, `Lô…`) và nút `MathType ⇄ LaTeX` thành thẻ có khoảng cách `5 px`, viền bo góc `6.5 px`, đổi nền/viền khi hover và con trỏ bàn tay; (3) sửa nút `Ω ▾` hỗ trợ tiền tố `text:` căn giữa bên trái mũi tên; (4) làm dịu màu sọc xen kẽ bảng Xem trước theo từng theme.
  - **Nền tảng v1.0.0:** hộp thoại **Tùy chọn xuất Word (`.docx`)**, **Xuất PDF sạch** qua Edge/Chrome headless, **HTML độc lập nâng cao**, **Xuất hàng loạt (`Lô…`)**.
  - **Nền tảng v0.9.0:** `syntax.rs` (8 nhóm ngôn ngữ) & `workspace.rs` (Callout 5 loại, dán ảnh/bảng, bảng ký hiệu `Ω`, soạn thảo thông minh, Lightbox ảnh, cây thư mục đa cấp, kéo thả/ghim tab, đổi tên tệp).
  - **Nền tảng v0.8.0:** khôi phục phiên, lịch sử tab (`30` tệp), lưu riêng `view type` & `math_mode`, `Cambria Math`, GUI 2 tầng, Undo/Redo 100 bước, Bảng lệnh nhanh nâng cấp.
- **Bằng chứng kiểm thử thực tế:**
  - `cargo test --release`: **53/53 bài đạt** (`1.13s`, `3` cảnh báo cũ không đổi, `D:\dev\Markdown Tabs\logs\test-v1.0.1.log`).
  - `cargo build --release`: hoàn tất (`21.87s`, `D:\dev\Markdown Tabs\logs\build-v1.0.1.log`).
  - `MarkdownTabs.exe`: **`14.129.152` bytes** tại `D:\dev\Markdown Tabs\runtime\MarkdownTabs.exe`.
  - Gói phát hành: **`6.422.797` bytes** (`03_ONEDRIVE_BACKUP\releases\MarkdownTabs-Rust_v1.0.1.zip`, 9 tệp).
  - Bằng chứng v1.0.0 giữ nguyên hiệu lực cho lõi xuất: `Test-Xuat-file_v1.0.0.docx` (`4` trang, `3` bảng, `9` `InlineShapes`, `22` `OMaths`), `Test-v1.0.0-Clean.pdf` (`45.099` bytes, `%PDF-`).
- **Bộ tài liệu đầy đủ:**
  - Changelog v1.0.1: `docs/GHI-CHU-v1.0.1.md` (kèm `v1.0.0`, `v0.9.0`, `v0.8.0`)
  - Cấu trúc dự án: `docs/CAU-TRUC-DU-AN.md`
  - Nhật ký phát triển: `docs/NHAT-KY-PHAT-TRIEN.md`
  - Thiết kế gốc v0.8–v1.0: `docs/DE-XUAT-CAI-TIEN-v0.8-v1.0.md`
  - Demo tham chiếu: `docs/demo-v0.8.0.html`

## Việc còn lại / hướng phát triển tương lai (nếu cần)
1. **Nghiệm thu trực quan trên Windows thật:** đóng bản cũ đang chạy, cài đặt từ `03_ONEDRIVE_BACKUP\releases\MarkdownTabs-Rust_v1.0.1.zip` (hoặc chạy thẳng `D:\dev\Markdown Tabs\runtime\MarkdownTabs.exe`) để xác nhận trực quan 3 sửa đổi giao diện (`Mục lục`, cụm nút `Xuất`, biểu tượng `Ω ▾`).
2. **Hạng mục đã tạm hoãn** (mở rộng sau `v1.0.x` nếu người dùng có nhu cầu): sơ đồ Mermaid, hiển thị thẻ YAML Frontmatter, chọn tệp mẫu `.docx` template riêng của công ty.
