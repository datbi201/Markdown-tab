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

---

## 2026-12-22 — Triển khai, kiểm thử & phát hành v0.9.0

### Các bước đã thực hiện
1. **Sao lưu v0.8.0:** chép `01_REPO_GITHUB\src-rust` (`23/23` tệp, trừ `target`) sang `03_ONEDRIVE_BACKUP\legacy_versions\MarkdownTabs_Rust_v0.8.0_src`.
2. **Tách & thêm module mới:**
   - `src-rust/src/syntax.rs`: tô màu cú pháp nội bộ cho 8 nhóm ngôn ngữ (Python, Shell/PowerShell, SQL, JSON, YAML/TOML, Rust, HTML/CSS/JS/TS, LaTeX), thích ứng 3 theme Sáng/Sepia/Tối và xuất HTML.
   - `src-rust/src/workspace.rs`: Callout 5 loại, dán ảnh PNG `assets/` (`arboard` feature `image-data`), chuyển bảng Excel/Word TSV sang Markdown, tick task trong nguồn, soạn thảo thông minh (tiếp nối danh sách khi `Enter`, `Tab`/`Shift+Tab` thụt/giảm thụt lề, xem thử công thức nổi), chỉnh sửa bảng Markdown, cây thư mục đa cấp, tìm xuyên thư mục không dấu, mở File Explorer.
3. **Tích hợp vào `main.rs`, `features.rs`, `docx.rs`:**
   - Callout đồng bộ trên Xem trước, HTML và DOCX (bảng 1 ô nền màu + thanh viền trái).
   - Bảng ký hiệu `Ω` (3 tab: Hy Lạp, Toán tử, Đơn vị kỹ thuật ăn mòn).
   - Menu bảng trực quan, Lightbox ảnh, tick ô công việc, tô sáng dòng hiện tại, kéo thả & ghim tab (lưu phiên), hộp thoại đổi tên tệp.
4. **Sửa lỗi trong quá trình build & test:**
   - Đổi `align_table_lines` sang `pub fn` và tách biến `cancel` trong hộp thoại đổi tên tệp (`E0499`).
   - Kiểm thử `detects_callout_and_table_ops` phát hiện `pulldown-cmark` có thể tách `[!WARNING]` thành nhiều `Span` → sửa `split_callout_blocks` ghép phần văn bản đầu trước khi khớp `[!KIND]`.
5. **Bằng chứng kiểm thử thực tế:**
   - `cargo test --release`: **50/50 bài đạt (0 lỗi, 0.56s)** (`D:\dev\Markdown Tabs\logs\test-v0.9.0-final.log`).
   - `MarkdownTabs.exe`: `13,967,360` bytes tại `D:\dev\Markdown Tabs\runtime\MarkdownTabs.exe`.
   - **Word COM thật:** `Test-Xuat-file_v0.9.0.docx` (`5` trang, `3` bảng, `9` `InlineShapes`, `22` `OMaths`); `Test-v0.9.0-Callout-Syntax.docx` (`1` trang, `5` bảng Callout, `1` `OMaths`).
   - **Edge thật:** `Test-v0.9.0-Callout-Syntax.html` (`D:\dev\Markdown Tabs\screenshots\callout-syntax-v0.9.0.png`) xác nhận đủ 5 Callout, tô màu cú pháp Python & SQL, bảo vệ `$` tiền tệ (`currency_ok=True`) và MathML trong Callout.

---

## 2026-12-22 — Triển khai, kiểm thử & phát hành v1.0.0

### Các bước đã thực hiện
1. **Sao lưu v0.9.0:** chép `01_REPO_GITHUB\src-rust` (`25/25` tệp, trừ `target`) sang `03_ONEDRIVE_BACKUP\legacy_versions\MarkdownTabs_Rust_v0.9.0_src`.
2. **Nâng cấp `src-rust/src/docx.rs`:** thêm `DocxOpts` (lưu trong `session.json`), 2 preset (`report_vn`, `compact_preset`), `A4`/`Letter`, Dọc/Ngang, font/cỡ chữ/giãn dòng/lề, tự động đánh số mục (`1.`, `1.1.`), Mục lục tự động (`TOC \o "1-3" \h \z \u` + `updateFields`), `header1.xml` & `footer1.xml` (`Trang X / Y`), giữ tương thích hàm `build(...)` cũ.
3. **Thêm `src-rust/src/export.rs`:** tự dò Edge/Chrome xuất PDF sạch qua `--headless=new --print-to-pdf --no-pdf-header-footer` (có dự phòng mở trình duyệt) và `BatchConfig` / `collect_folder_md`.
4. **Nâng cấp `src-rust/src/features.rs` & `main.rs`:**
   - Hộp thoại **Tùy chọn xuất Word (`.docx`)** và hộp thoại **Xuất hàng loạt (`Lô…`)**.
   - `html_from_markdown_rich`: thanh Mục lục nổi bên trái, thanh công cụ đỉnh (`MathType ⇄ LaTeX`, 3 giao diện Sáng/Giấy ấm/Tối, `In / PDF`), nút `Sao chép` trên từng khối mã nguồn.
   - Dọn cảnh báo Rust 1.97.1 (`Stroke::new(x.y_f32, ...)`, `unused_mut`, `allocate_new_ui`, xóa `ensure_plain_font_note`): cảnh báo kiểm thử giảm từ **58 → 3**.
5. **Bằng chứng kiểm thử thực tế:**
   - `cargo test --release`: **53/53 bài đạt (0 lỗi, 1.48s)** (`D:\dev\Markdown Tabs\logs\test-v1.0.0.log`).
   - `MarkdownTabs.exe`: `14,115,840` bytes tại `D:\dev\Markdown Tabs\runtime\MarkdownTabs.exe`.
   - **Word COM thật:** `Test-Xuat-file_v1.0.0.docx` (`4` trang, `3` bảng, `9` `InlineShapes`, `22` `OMaths`).
   - **Edge thật:** `Test-Xuat-file_v1.0.0.html` (`D:\dev\Markdown Tabs\screenshots\html-v1.0.0.png`).
   - **PDF sạch thật:** `Test-v1.0.0-Clean.pdf` (`45,099` bytes, magic `%PDF-`).

---

## 2026-12-23 — Sửa lỗi giao diện & phát hành v1.0.1

### Nguyên nhân & khắc phục
1. **Sao lưu v1.0.0:** chép `01_REPO_GITHUB\src-rust` (`26/26` tệp, trừ `target`) sang `03_ONEDRIVE_BACKUP\legacy_versions\MarkdownTabs_Rust_v1.0.0_src`.
2. **Mục lục bên trái che chữ (`src-rust/src/main.rs`):** do `rect_filled` được gọi sau `ui.horizontal(...)` nên vẽ đè lên nhãn tiêu đề. Đã giữ chỗ 2 slot `Shape::Noop` (`bg_slot`, `bar_slot`) trước khi vẽ nhãn chữ, đổi nền sang `ac.gamma_multiply(0.12)` (sáng) / `0.22` (tối), thanh dọc `3.0 px` và pha màu chữ tương phản cao (`mix(base_ink, ac, 0.55 / 0.72)`).
3. **Nút Xuất dính sát & thiếu hiệu ứng hover (`src-rust/src/features.rs`):** thêm hàm `toolbar_chip` (nền, viền bo góc `6.5`, đổi màu khi di chuột, con trỏ `PointingHand`) và thay dải phẳng cũ bằng các thẻ tách biệt (`item_spacing.x = 5.0`) cho `Word`, `PDF`, `MD`, `HTML`, `In`, `Lô…` và nút `MathType ⇄ LaTeX`; đồng thời dọn nhánh màu thừa trong `toolbar_chip` và bổ sung `PointingHand` cho `ibtn_w` / `icon_menu_impl`.
4. **Nút ký hiệu `Ω ▾` không thấy biểu tượng (`src-rust/src/features.rs`):** `icon_menu_impl` chưa xử lý tiền tố `text:` như `ibtn_w`. Đã thêm nhánh vẽ chữ trực tiếp căn giữa tại `rect.left() + 14.5`; font `InterSemiBold` fallback về `DejaVuSans-Bold` đầy đủ ký tự Hy Lạp `Ω`.
5. **Sọc xen kẽ bảng Xem trước (`src-rust/src/main.rs`):** thu gọn đệm dọc `2.0 → 1.0` và dùng màu phủ mờ dịu theo từng theme (Sáng alpha `9`, Sepia alpha `14`, Tối alpha `10`).

### Bằng chứng kiểm thử thực tế
- `cargo test --release`: **53/53 bài đạt (0 lỗi, 1.13s, 3 cảnh báo cũ)** (`D:\dev\Markdown Tabs\logs\test-v1.0.1.log`).
- `cargo build --release`: hoàn tất (`21.87s`, `D:\dev\Markdown Tabs\logs\build-v1.0.1.log`).
- `MarkdownTabs.exe`: `14,129,152` bytes tại `D:\dev\Markdown Tabs\runtime\MarkdownTabs.exe`.
- Gói phát hành: `03_ONEDRIVE_BACKUP\releases\MarkdownTabs-Rust_v1.0.1.zip` (`6,422,797` bytes, 9 tệp).
