# Markdown Tabs v1.0.0 — Ghi chú phát hành (Changelog)

Ngày phát hành: **2026-12-22**

Bản **1.0.0** hoàn tất trọn vẹn lộ trình nâng cấp 3 chặng (`v0.8.0 → v0.9.0 → v1.0.0`) đã chốt trong `docs/DE-XUAT-CAI-TIEN-v0.8-v1.0.md`.

## 1. Tính năng mới nổi bật

- **Hộp thoại Tùy chọn xuất Word (`.docx`) chuyên nghiệp (nút `Word`, lưu vào `session.json`):**
  - **2 cấu hình nhanh:** **Báo cáo kỹ thuật VN** (`A4`, `Times New Roman 12 pt`, giãn `1.3`, lề đóng quyển Trái `3.0 cm` · Phải/Trên/Dưới `2.0 cm`, đánh số đề mục, Mục lục tự động, đánh số trang) và **Bản gọn đọc nhanh** (`A4`, `Calibri 11 pt`, giãn `1.1`, lề chuẩn `2.0 cm`).
  - **Khổ giấy & hướng giấy:** `A4` / `Letter`; **Dọc (Portrait)** / **Ngang (Landscape)** — tự động tính lại tổng bề rộng bảng và ảnh tối đa theo khổ giấy!
  - **Typography & lề trang:** font (`Times New Roman`, `Arial`, `Segoe UI`, `Calibri`), cỡ chữ thân (`10 / 11 / 12 / 13 pt`), giãn dòng (`1.0 / 1.15 / 1.3 / 1.5`), lề (**Đóng quyển** / **Chuẩn** / **Hẹp**).
  - **Cấu trúc báo cáo chuẩn Word:**
    - Tự động đánh số đề mục (`1.`, `1.1.`, `1.1.1.`).
    - Chèn **Mục lục tự động** (`TOC \o "1-3" \h \z \u`) kèm bản xem trước tĩnh và cờ `updateFields` để Word cập nhật số trang tức thì.
    - **Header / Footer** tùy chỉnh + đánh số trang **`Trang X / Y`** (`PAGE` / `NUMPAGES`).
  - Công thức luôn xuất chuẩn **OMML Equation** (sửa được trực tiếp bằng Equation/MathType trong Word); Callout giữ khung màu & thanh viền trái.
- **Xuất PDF sạch trực tiếp (`src-rust/src/export.rs`):**
  - Nút **`PDF`** tự động tìm **Microsoft Edge** hoặc **Google Chrome** có sẵn trên Windows để xuất thẳng tệp `.pdf` qua chế độ nền (`--headless=new --print-to-pdf --no-pdf-header-footer`) — **không dính đường dẫn `file:///`**, không dính ngày giờ ở mép trang!
  - **Dự phòng an toàn:** nếu máy không có Edge/Chrome, tự mở bản HTML sạch trong trình duyệt mặc định để chọn *Lưu thành PDF*.
- **HTML độc lập nâng cao (`html_from_markdown_rich`):**
  - **Thanh Mục lục nổi bên trái** (tự ẩn gọn trên màn hình nhỏ).
  - **Thanh công cụ trên đỉnh** ngay trong tệp HTML: chuyển đổi **`MathType ⇄ LaTeX`**, chuyển nhanh **3 giao diện** (`Sáng` / `Giấy ấm Sepia` / `Tối`), và nút **`In / PDF`**.
  - Nút **`Sao chép`** trên từng khối mã nguồn.
  - Tự động ẩn toàn bộ thanh công cụ / mục lục / nút sao chép khi in (`@media print`).
  - Giữ nguyên: bảo vệ dấu `$` tiền tệ, nhúng ảnh `data:image/`, Callout 5 loại, tô màu cú pháp 8 nhóm ngôn ngữ.
- **Xuất hàng loạt (nút `Lô…` & Bảng lệnh nhanh):**
  - Chọn nguồn: **Các tab đang mở** hoặc **Cả thư mục của tệp hiện tại** (tùy chọn bao gồm thư mục con).
  - Chọn định dạng (có thể chọn nhiều cùng lúc): **`.docx`**, **`.html`**, **`.pdf`**.
  - Báo cáo kết quả từng tệp (thành công / lỗi) và nút **Mở thư mục kết quả**.
- **Dọn cảnh báo biên dịch Rust 1.97.1:**
  - Chuyển toàn bộ `Stroke::new(x.y, ...)` sang `x.y_f32`, bỏ `unused_mut`, cập nhật `allocate_ui_at_rect` → `allocate_new_ui`, giảm cảnh báo chế độ kiểm thử từ **58** xuống còn **3** cảnh báo vô hại.

## 2. Cấu trúc module mới

- `src-rust/src/export.rs` — Tự dò Edge/Chrome xuất PDF sạch không header/footer, thu thập tệp thư mục cho xuất hàng loạt (`BatchConfig`).

## 3. Kết quả kiểm thử thực tế (2026-12-22)

- **`cargo test --release`:** **53/53 bài đạt** (`0` lỗi, `0` bỏ qua, `1.48s`) — log tại `D:\dev\Markdown Tabs\logs\test-v1.0.0.log`.
  - Gồm **3 bài kiểm thử mới** cho v1.0.0: `docx_report_vn_opts_produce_toc_hf_and_numbering`, `html_v100_has_toc_theme_and_math_toggle`, `headless_pdf_creates_valid_pdf_when_browser_exists`.
- **Microsoft Word thật (COM):** `Test-Xuat-file_v1.0.0.docx` (`4` trang, `3` bảng, `9` `InlineShapes`, `22` `OMaths`).
- **Microsoft Edge thật:** `Test-Xuat-file_v1.0.0.html` (`D:\dev\Markdown Tabs\screenshots\html-v1.0.0.png`) xác nhận hiển thị sắc nét Mục lục nổi bên trái, nút `MathType`, `Giao diện`, `In / PDF`, ảnh nhúng `data:image/`, bảng và công thức.
- **PDF sạch thật:** `D:\dev\Markdown Tabs\test-out\Test-v1.0.0-Clean.pdf` (`45.099` bytes, header `%PDF-` hợp lệ).
- **Bản chạy thử:** `D:\dev\Markdown Tabs\runtime\MarkdownTabs.exe` (`14.115.840` bytes).
- **Gói phát hành:** `03_ONEDRIVE_BACKUP\releases\MarkdownTabs-Rust_v1.0.0.zip`.
- **Lưu ý:** Chưa thao tác trực quan trực tiếp từng hộp thoại bên trong cửa sổ `MarkdownTabs.exe` v1.0.0 (khuyến nghị đóng bản cũ và mở `D:\dev\Markdown Tabs\runtime\MarkdownTabs.exe` để nghiệm thu toàn bộ trải nghiệm v1.0.0).
