# Nhật ký phát triển Markdown Tabs

Ghi lại theo thứ tự thời gian các mốc phân tích, quyết định kỹ thuật, lỗi phát hiện & sửa, và bằng chứng kiểm thử thực tế.

---

## 2026-12-22 — Rà soát sâu, đề xuất v0.8–v1.0 & demo tương tác

- **Đọc & đối chiếu thực tế:** rà soát toàn bộ 9 tệp mã nguồn Rust (`src-rust/src/`), `BAN-GIAO.md`, `LICHSU-REV.md` và 3 ảnh chụp giao diện `docs/0.7.3-1/2/3.png`.
- **Phát hiện 10 lỗi / điểm nghẽn gốc (B1–B10)** từ mã nguồn v0.7.10:
  - `B1`: `Ctrl+P` bị bắt trùng ở `features.rs:495` không kiểm `!shift` nên `Ctrl+Shift+P` kích hoạt nhầm in PDF.
  - `B2`: `html_from_markdown` bỏ qua `escape_currency_for_parse`.
  - `B3`: `Block::Code` đặt `break_anywhere = true` gây vỡ chữ giữa từ.
  - `B4`: `math.rs:778` dùng font sans-serif `Inter` thay vì font toán serif; `main.rs:944` có cờ cứng `disp && false`; thiếu nút chuyển `MathType ⇄ LaTeX`.
  - `B5`: `right_reserve` tính cứng (`320` / `515 px`).
  - `B6`–`B10`: Bảng lệnh nhanh tĩnh, lưu phiên thiếu nhiều trường, Undo tách rời, cảnh báo đóng tab khác, `main.rs` đơn khối 4.313 dòng.
- **Sản phẩm chốt (commit `1e65220`):**
  - `docs/DE-XUAT-CAI-TIEN-v0.8-v1.0.md` (lộ trình 3 chặng `v0.8.0 → v0.9.0 → v1.0.0`).
  - `docs/demo-v0.8.0.html` (chạy ngoại tuyến 0 URL ngoài, `node --check exit: 0`, đã kiểm tra trực quan qua Microsoft Edge headless sau khi sửa căn giữa dấu `{` ở `cases`, móc căn SVG liền mạch, vị trí nút `+` và hộp mẫu công thức `Σ`).

---

## 2026-12-22 — Triển khai, kiểm thử & phát hành v0.8.0

### Quyết định kỹ thuật đã thống nhất với người dùng
1. **Tổ chức build ngoài `My Projects`:** tạo `D:\dev\Markdown Tabs\` gồm `target\`, `runtime\`, `test-out\`, `screenshots\`, `logs\`. `My Projects\Markdown Tabs\` chỉ giữ mã nguồn git và release zip / backup bản cũ.
2. **Quản lý phiên & lịch sử tab:**
   - Mở lại app tự khôi phục các tab cũ đang mở dở; mở file mới từ Explorer sẽ **ghép thêm** vào phiên cũ.
   - Lưu lịch sử tab đã đóng giữa các phiên (`closed`, tối đa **30** tệp).
   - Lưu riêng **`per_file_state`** cho từng tệp (`view`: Edit/Preview/Split và `math_mode`: MathType/LaTeX).
   - Tab chưa lưu vẫn hỏi xác nhận trước khi thoát để bảo vệ dữ liệu.
3. **Font toán học không dính bản quyền:** nạp động `Cambria Math` (`C:\Windows\Fonts\cambria.ttc`, index `1`) ở runtime; dự phòng `DejaVuMathTeXGyre.ttf` rồi `DejaVuSans` nhúng sẵn.

### Các bước đã thực hiện
1. **Sao lưu v0.7.10:** chép toàn bộ `01_REPO_GITHUB\src-rust` (23/23 tệp, trừ `target`) sang `03_ONEDRIVE_BACKUP\legacy_versions\MarkdownTabs_Rust_v0.7.10_src`.
2. **Nâng cấp mã nguồn Rust lên `0.8.0`:**
   - `Cargo.toml` + `main.rs`: nâng phiên bản `0.8.0` / `0.8.0-rust`.
   - `math.rs`: chuyển sang `FontFamily::Name("MathFont")` / `MathFontBold`, căn giữa công thức đa dòng (`\\`) với giãn dòng `0.42 × cỡ chữ`.
   - `main.rs`: mở rộng `Session` & `FileViewState` (tương thích ngược JSON cũ), `Doc` Undo/Redo 100 bước, `ThemeMode` (Sáng / Giấy ấm Sepia / Tối), nạp động font `Cambria Math` / `Times New Roman` / `Segoe UI`, `show_math` hỗ trợ chuyển `MathType ⇄ LaTeX` toàn cục & từng công thức, `Block::Code` bỏ `break_anywhere` + nút `Ngắt dòng: Bật/Tắt`, Mục lục tự sáng theo vị trí cuộn + thu/mở nhánh H1–H6, nhớ kích thước/vị trí cửa sổ & độ rộng cột.
   - `features.rs`: sửa `Ctrl+P` (B1), sửa `$` tiền tệ HTML/PDF (B2), đo động cụm phải header (B5), thanh công cụ 2 tầng có nhãn xuất + màu nhóm nhẹ + Undo/Redo + `MathType`/`LaTeX`, nâng cấp Bảng lệnh nhanh (`↑`/`↓`/`Enter`, tìm không dấu `fold_vi`, `@` tiêu đề, `:` dòng, chuyển tab), thông báo giữ tab chưa lưu khi đóng tab khác.
   - Bổ sung **6 kiểm thử đơn vị mới**: `session_v080_roundtrip_and_backwards_compat`, `doc_undo_redo_multi_step`, `page_width_modes_respect_bounds`, `math_multiline_newline_layout`, `html_export_preserves_currency_dollars`, `fold_vi_strips_diacritics_and_d_stroke`.
3. **Sửa lỗi trong quá trình build:**
   - Lần build 1 (`test-v0.8.0.log`): gặp 3 lỗi kiểu dữ liệu nhỏ (`egui::Response::on_hover_text` move value ở `show_math`, và `ctx.data_mut().remove()` trả `()` thay vì `Option<Vec<u64>>`). Đã sửa ngay.
   - Lần test 2: **42/43 đạt**; `math_multiline_newline_layout` báo `No fonts available until first call to Context::run()`. Đã bọc `ctx.run(...)` đúng chuẩn `egui`.
   - Lần test 3 (`test-v0.8.0-final.log`): **43/43 bài đạt (0 lỗi, 0.87s)**!
4. **Biên dịch release & xuất thử:**
   - `MarkdownTabs.exe`: `13,592,576` bytes tại `D:\dev\Markdown Tabs\runtime\MarkdownTabs.exe`.
   - `D:\dev\Markdown Tabs\test-out\Test-Xuat-file_v0.8.0.docx` (`98,050` bytes): mở bằng **Microsoft Word COM thật** → `5` trang, `3` bảng, `9` `InlineShapes`, `22` `OMaths`.
   - `D:\dev\Markdown Tabs\test-out\Test-Xuat-file_v0.8.0.html` (`116,939` bytes): mở bằng **Microsoft Edge headless** (`D:\dev\Markdown Tabs\screenshots\html-export-v0.8.0.png`) → `22` `<math>`, `3` `<table>`, `8` ảnh `data:image/`.
5. **Smoke test exe trên Windows:** chạy thử `MarkdownTabs.exe`; do trên máy đang mở sẵn bản cũ đã cài đặt (`PID 43092`), cơ chế single-instance IPC chuyển tiếp tệp đúng thiết kế và thoát sạch (`stderr`/`stdout` rỗng).
6. **Cập nhật bộ tài liệu:** `CLAUDE.md`, `BAN-GIAO.md`, `LICHSU-REV.md`, `docs/CAU-TRUC-DU-AN.md`, `docs/GHI-CHU-v0.8.0.md`, `docs/NHAT-KY-PHAT-TRIEN.md`.
