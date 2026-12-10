# Markdown Tabs v0.7.9 — Khung xem trước chạy tự do theo cửa sổ & phân bổ cột bảng thông minh

- **Khung hiển thị Xem trước co giãn tự do theo cửa sổ (`compute_preview_layout`):**
  - Bỏ giới hạn cố định khổ giấy `840 px` trong khung Xem trước: văn bản, tiêu đề, danh sách, trích dẫn, khối mã và hình ảnh nay chảy tự do (`text flow`) theo toàn bộ bề rộng khả dụng của cửa sổ hoặc khung Xem trước ở chế độ Chia đôi, vẫn giữ lề/bo góc gọn gàng và cô lập từng khối để không tràn mép phải.
- **Phân bổ độ rộng cột bảng theo nội dung (`compute_table_col_widths`):**
  - Thay cơ chế chia đều cứng nhắc + kẹp `col_w` cũ bằng bộ tính độ rộng theo từng cột:
    - Cột ngắn (`STT`, `Mã`, `Đơn vị`...) giữ đúng độ rộng gọn theo nội dung, không chiếm chỗ vô ích và không bị ép nhỏ dưới độ rộng tự nhiên.
    - Cột mô tả/dữ liệu dài nhận phần bề rộng dư tương xứng với nội dung thực tế thay vì bị bó hẹp ở mức chia đều.
    - Bảng nhiều cột vượt bề rộng cửa sổ giữ ngưỡng đọc tối thiểu cho từng cột (ưu tiên ngắt dòng theo ranh giới từ, chỉ bẻ giữa chuỗi với URL/hash > 22 ký tự) kết hợp thanh cuộn ngang cục bộ của bảng để toàn bộ các cột đều hiển thị đầy đủ nội dung cần thiết.
- **Kiểm thử:** Cập nhật `preview_layout_never_overflows_viewport` (xác nhận bề rộng khung hiển thị mở rộng > 1200 px ở cửa sổ `1400 px` mà vẫn không tràn `ScrollArea`) và bổ sung `table_col_widths_preserve_readability_and_proportions`.
