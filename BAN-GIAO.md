# Bàn giao Markdown Tabs

Cập nhật lần cuối: 2026-12-11.

## Hiện trạng
- **Bản mới nhất: v0.7.10 (Rust native)**, làm ngày 2026-12-11.
- Hoàn thiện hiển thị bảng co giãn tự động (auto-resize) khớp 100% bề rộng khung xem trước, bỏ thanh cuộn ngang:
  1. Bỏ hoàn toàn `ScrollArea::horizontal()` ở `Block::Table` và thay `egui::Grid` (từng lưu vết cột rộng cũ khi thu hẹp cửa sổ) bằng bố cục hàng trực tiếp theo `col_widths`.
  2. `compute_table_col_widths` luôn phân bổ tổng bề rộng các cột + khoảng cách bằng đúng bề rộng khung hiển thị (`block_w`), tự co giãn theo kích thước ngang cửa sổ; cột ngắn (`Mã`, `STT`…) giữ gọn, cột dài nhận phần rộng tương xứng.
  3. Ngắt dòng theo từ tự nhiên kết hợp ngưỡng `tok_limit` động theo bề rộng từng cột để bảng nhiều cột không tràn viền khi thu hẹp cửa sổ.
  4. Kế thừa v0.7.9: bỏ giới hạn khổ giấy cố định `840 px` (`compute_preview_layout`) để text flow chảy tự do theo kích thước cửa sổ; đạt 37/37 unit test `cargo test --release`.
- Nền tảng v0.7.x trước đó:
  - v0.7.8: Điều hướng bàn phím `Home`, `End`, `Page Up`, `Page Down`, `Shift+Page Up/Down` cho Xem trước, Soạn thảo, Chia đôi và Trang bắt đầu.
  - v0.7.7: Thoát `$` tiền tệ trước khi parse AST (`escape_currency_for_parse`), cô lập `max_rect` từng block và cuộn ngang cục bộ cho công thức dài.
  - v0.7.1–v0.7.6: Khung đỉnh 2 tầng, thanh bên Mục lục/Thư mục, Tìm/Thay thế đếm `x/y`, Cuộn đồng bộ 2 chiều, Zoom nội dung và căn chỉnh `outer_margin` thuần dọc.
- Chi tiết phát hành: `docs/GHI-CHU-v0.7.10.md`. Bản demo tham chiếu: `docs/demo-v0.7.0.html`.

## Việc đang chờ
1. Kiểm tra đối chiếu xuất DOCX/HTML với `mau-thu/Test-Xuat-file_v0.6.md` (Sáng/Tối, Chia đôi, Word thật / Edge) khi có thay đổi liên quan tới xuất file.
- Đã kiểm tra trực quan trên Windows với `BB2_Rev.0.0_De-cuong.md` (bản `v0.7.10`): bảng auto-resize khớp bề rộng khung xem, không còn thanh cuộn ngang, người dùng xác nhận hoạt động tốt.
