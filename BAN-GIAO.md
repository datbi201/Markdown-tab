# Bàn giao Markdown Tabs

Cập nhật lần cuối: 2026-12-11.

## Hiện trạng
- **Bản mới nhất: v0.7.9 (Rust native)**, làm ngày 2026-12-11.
- Điều chỉnh khung hiển thị Xem trước co giãn tự do theo kích thước cửa sổ và phân bổ độ rộng cột bảng theo nội dung thực tế:
  1. Bỏ giới hạn cố định khổ giấy `840 px` (`compute_preview_layout`): văn bản và các khối nội dung chảy tự do (`text flow`) theo bề rộng cửa sổ/khung Xem trước (kể cả chế độ Chia đôi) mà vẫn cô lập từng khối không tràn mép phải; ảnh rộng tự co vừa khung khả dụng thay vì bị chặn ở `860 px`.
  2. Thay cơ chế chia đều cột bảng (`compute_table_col_widths`): cột ngắn giữ gọn đúng nhu cầu, cột nội dung dài được cấp phần bề rộng tương xứng, bảng nhiều cột vượt khung giữ ngưỡng đọc tối thiểu cho từng cột (ngắt dòng theo ranh giới từ, chỉ `break_anywhere` với chuỗi không khoảng trắng > 22 ký tự) kết hợp cuộn ngang cục bộ để không cột nào bị ép quá hẹp.
  3. Cập nhật unit test `preview_layout_never_overflows_viewport` và bổ sung `table_col_widths_preserve_readability_and_proportions` (tổng 37/37 unit test `cargo test --release` đạt).
- Nền tảng v0.7.x trước đó:
  - v0.7.8: Điều hướng bàn phím `Home`, `End`, `Page Up`, `Page Down`, `Shift+Page Up/Down` cho Xem trước, Soạn thảo, Chia đôi và Trang bắt đầu.
  - v0.7.7: Thoát `$` tiền tệ trước khi parse AST (`escape_currency_for_parse`), cô lập `max_rect` từng block và cuộn ngang cục bộ cho bảng & công thức dài.
  - v0.7.1–v0.7.6: Khung đỉnh 2 tầng, thanh bên Mục lục/Thư mục, Tìm/Thay thế đếm `x/y`, Cuộn đồng bộ 2 chiều, Zoom nội dung và căn chỉnh `outer_margin` thuần dọc.
- Chi tiết phát hành: `docs/GHI-CHU-v0.7.9.md`. Bản demo tham chiếu: `docs/demo-v0.7.0.html`.

## Việc đang chờ
1. Mở `MarkdownTabs.exe` kiểm tra trực quan trên cửa sổ phóng to, thu hẹp và chế độ Chia đôi với tài liệu có nhiều bảng nhiều cột / cột mô tả dài và `mau-thu/Test-Xuat-file_v0.6.md`.
