# Markdown Tabs v0.7.10 — Bảng co giãn tự động 100% theo bề rộng khung xem (không cuộn ngang)

- **Tổng độ rộng bảng luôn bằng bề rộng khung hiển thị (`compute_table_col_widths`):**
  - Gỡ bỏ hoàn toàn thanh cuộn ngang (`ScrollArea::horizontal`) khỏi bảng.
  - Thay `egui::Grid` (vốn lưu vết độ rộng cột cũ khi kéo co cửa sổ) bằng bố cục hàng trực tiếp khóa đúng bề rộng từng cột trong mỗi khung hình: khi kéo thay đổi kích thước ngang cửa sổ hoặc thanh chia Chia đôi, tất cả các cột tự động co giãn (auto-resize) mượt mà theo tỉ lệ để vừa khít 100% bề rộng khung xem.
  - Cột ngắn (`STT`, `Mã`…) vẫn giữ gọn; phần bề rộng còn lại phân bổ tương xứng cho các cột mô tả/nội dung dài.
- **Ngắt dòng thông minh theo độ rộng từng cột (`spans_to_job`):**
  - Tự tính ngưỡng ký tự vừa cột để ưu tiên ngắt dòng theo ranh giới từ và chỉ bẻ giữa chuỗi với token dài hơn bề rộng cột, giúp bảng nhiều cột trên cửa sổ hẹp không bị tràn mép phải.
- **Kiểm thử:** Cập nhật `table_col_widths_preserve_readability_and_proportions` kiểm tra bảng khớp đúng bề rộng khung nhìn ở `1300 px`, `900 px`, `520 px`, kiểm tra bảng 10 cột, và kiểm tra co giãn lặp lại `1360 → 680 → 1180 px` trên cùng `egui::Context`.
