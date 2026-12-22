# Cấu trúc dự án Markdown Tabs

Cập nhật lần cuối: 2026-12-22 (từ phiên bản **v0.8.0**).

## 1. Phân tách 2 vùng lưu trữ

Dự án được tách rạch ròi giữa **vùng phát triển / build tạm** (nhẹ, không đồng bộ đám mây) và **vùng mã nguồn & phát hành** (git + zip release):

### A. Vùng build & kiểm thử (`D:\dev\Markdown Tabs\`)
Chứa toàn bộ dữ liệu trung gian, nặng, có thể tái tạo được bất cứ lúc nào:

- `D:\dev\Markdown Tabs\target\` — Thư mục biên dịch Rust (`CARGO_TARGET_DIR`).
- `D:\dev\Markdown Tabs\runtime\` — Bản chạy thử nội bộ (`MarkdownTabs.exe`).
- `D:\dev\Markdown Tabs\test-out\` — Tệp xuất kiểm thử (`.docx`, `.html`, `.pdf`).
- `D:\dev\Markdown Tabs\screenshots\` — Ảnh chụp giao diện phục vụ kiểm tra trực quan.
- `D:\dev\Markdown Tabs\logs\` — Nhật ký build và kiểm thử tự động (`cargo test`).

### B. Vùng mã nguồn & phát hành (`D:\Google Drive\Other computers\NEC\My Projects\Markdown Tabs\`)
Chỉ lưu mã nguồn git và các gói phát hành chính thức:

- `01_REPO_GITHUB\` — Kho git chính (`origin`: `https://github.com/datbi201/Markdown-tab.git`):
  - `src-rust/` — Mã nguồn Rust native (`eframe` / `egui` 0.29):
    - `src/main.rs` — Vòng lặp ứng dụng, AST/parser Markdown, bảo vệ `$` tiền tệ, giao diện Sáng / Giấy ấm (Sepia) / Tối, trình xem, trình soạn thảo, lịch sử tab & lưu phiên theo từng tệp, Undo/Redo.
    - `src/features.rs` — Thanh đỉnh 2 tầng, thanh công cụ nhóm màu, Bảng lệnh nhanh (`Ctrl+Shift+P`), hộp thoại sửa lỗi/thống kê/phím tắt, xuất HTML/PDF/DOCX/MD/TXT.
    - `src/math.rs` — Bộ phân tích & vẽ công thức toán học (font serif `MathFont`, đa dòng `\\`, ma trận, hệ phương trình `cases`), xuất OMML (Word) và MathML (HTML).
    - `src/docx.rs` — Đóng gói tệp `.docx` chuẩn OOXML (`DocxOpts`, khổ dọc/ngang, lề, đánh số đề mục, Mục lục tự động, Header/Footer + số trang `Trang X / Y`).
    - `src/export.rs` — Tự dò Microsoft Edge / Google Chrome xuất PDF sạch (`--no-pdf-header-footer`) và gom tệp xuất hàng loạt (`BatchConfig`).
    - `src/fixer.rs` & `src/vn_tables.rs` — Sửa lỗi trình bày, font cũ TCVN3/VNI, ký tự Symbol/MathType, kiểm tra công thức.
    - `src/media.rs` — Xử lý ảnh cục bộ, `data:`, `http(s)` và thẻ HTML `<img>`.
    - `src/syntax.rs` — Tô màu cú pháp nội bộ (Python, Shell/PowerShell, SQL, JSON, YAML, Rust, HTML/CSS/JS, LaTeX) cho cả egui và HTML.
    - `src/workspace.rs` — Callout (`NOTE`/`TIP`/`IMPORTANT`/`WARNING`/`CAUTION`), dán ảnh PNG `assets/`, dán bảng Excel TSV, tick task, soạn thảo thông minh, chỉnh bảng Markdown, cây thư mục đa cấp, tìm xuyên thư mục và mở Explorer.
    - `src/icons.rs` & `src/icons_data.rs` — Biểu tượng vector nội tuyến.
    - `assets/` — Font mã nguồn mở nhúng sẵn (`Inter`, `DejaVuSans`, `JetBrainsMono`) và icon ứng dụng.
  - `docs/` — Bộ tài liệu thiết kế, demo HTML tương tác, ghi chú phát hành, cấu trúc dự án, nhật ký phát triển.
  - `mau-thu/` — Bộ tệp `.md` và ảnh mẫu dùng để kiểm thử xuất file.
  - `tools/` — Script phụ trợ (`gen_icons.py`).
  - `.github/workflows/build.yml` — Quy trình CI biên dịch tự động trên GitHub Actions.
  - `BAN-GIAO.md` — Trạng thái bàn giao hiện tại (handover).
  - `LICHSU-REV.md` — Bảng tóm tắt lịch sử mọi phiên bản.
  - `CLAUDE.md` — Quy tắc dự án dùng chung.
- `03_ONEDRIVE_BACKUP\` — Gói zip phát hành chính thức (`releases\MarkdownTabs-Rust_v*.zip`) và mã nguồn lưu trữ các bản cũ (`legacy_versions\`). Không đưa vào git.

## 2. Lưu trữ dữ liệu người dùng (Session)

Tệp cấu hình phiên làm việc (`session.json`) nằm tại thư mục cấu hình người dùng của hệ điều hành (`%APPDATA%\MarkdownTabs\session.json` trên Windows), tự lưu:
- Danh sách tab đang mở (`files`), tab đang chọn (`active_file`).
- Lịch sử tab đã đóng giữa các phiên (`closed`, tối đa **30** tệp).
- Trạng thái hiển thị riêng cho từng tệp (`per_file_state`): `view` (`edit` / `preview` / `split`) và `math_mode` (`mathtype` / `latex`).
- Giao diện (`theme_mode`: `light` / `sepia` / `dark`), màu chủ đạo (`accent`), font đọc (`reading_font`), độ rộng trang (`page_width`), thu phóng (`zoom`), `word_wrap`, `sync_scroll`, `autosave`.
- Bố cục cửa sổ: `window_size`, `window_pos`, `show_toc`, `sidebar_tab`, `ribbon_open`, `toc_width`, `split_width`.
- Tệp `session.json` cũ từ v0.7.x vẫn đọc được bình thường nhờ các giá trị mặc định tương thích ngược.

## 3. Luồng build, kiểm thử & phát hành chuẩn

1. **Sao lưu bản cũ** (chỉ khi nâng phiên bản): chép `01_REPO_GITHUB\src-rust` (trừ `target`) sang `03_ONEDRIVE_BACKUP\legacy_versions\MarkdownTabs_Rust_v<cu>_src` và kiểm đủ số tệp.
2. **Đặt biến môi trường build:** `CARGO_TARGET_DIR="D:\dev\Markdown Tabs\target"`.
3. **Chạy kiểm thử tự động:** `cargo test --release` (ghi log ra `D:\dev\Markdown Tabs\logs\`).
4. **Biên dịch bản release:** `cargo build --release`, chép `MarkdownTabs.exe` sang `D:\dev\Markdown Tabs\runtime\`.
5. **Kiểm tra xuất file & giao diện:** xuất thử DOCX/HTML từ `mau-thu/Test-Xuat-file_v0.6.md` vào `D:\dev\Markdown Tabs\test-out\`.
6. **Đóng gói release:** nén zip phát hành (kèm `MarkdownTabs.exe`, bộ cài đặt `Cai-dat-*` / `Go-cai-dat-*`, `README.md`, `LICENSE`, ghi chú phiên bản) vào `03_ONEDRIVE_BACKUP\releases\MarkdownTabs-Rust_v<moi>.zip`.
7. **Cập nhật tài liệu & git:** cập nhật `BAN-GIAO.md`, `LICHSU-REV.md`, `docs/GHI-CHU-v<moi>.md`, `docs/NHAT-KY-PHAT-TRIEN.md`, commit và push lên `origin main`.
