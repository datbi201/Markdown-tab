# Bàn giao Markdown Tabs

Cập nhật lần cuối: 2026-12-07.

## Hiện trạng
- **Bản mới nhất: v0.7.8 (Rust native)**, làm ngày 2026-12-07.
- Bổ sung điều hướng bàn phím đầy đủ cho Xem trước, Soạn thảo, Chia đôi và Trang bắt đầu:
  1. `Home` / `End` trong Xem trước và Trang bắt đầu: đi lên đầu file / xuống tận cùng (trong khung Soạn thảo giữ nguyên chuẩn về đầu / cuối dòng; `Ctrl+Home` / `Ctrl+End` về đầu / cuối file).
  2. `Page Up` / `Page Down`: cuộn lên / xuống 1 trang (ở Soạn thảo di chuyển cả con trỏ theo cột hiện tại và cuộn khung nhìn; ở Xem trước cuộn mượt theo chiều cao khung nhìn có khoảng gối đầu).
  3. `Shift+Page Up` / `Shift+Page Down`: đi lên đầu file / xuống tận cùng ở cả Xem trước, Soạn thảo và Trang bắt đầu; tự đồng bộ khung còn lại khi bật Cuộn đồng bộ 2 chiều ở chế độ Chia đôi; tự nhường phím khi đang mở hộp thoại hoặc gõ trong ô Tìm/Lọc.
  4. Cập nhật bảng phím tắt `F1` và bổ sung 4 unit test kiểm chứng (`nav_key_classification`, `scroll_target_calculation`, `preview_scroll_keyboard_navigation`, `editor_page_navigation_moves_cursor_and_scroll`).
- Nền tảng giao diện v0.7.x (từ v0.7.7 trở về trước):
  - Sửa gốc lỗi trang giấy Xem trước bị kéo phình quá lề phải khi tài liệu chứa nhiều `$` tiền tệ (`escape_currency_for_parse`, cô lập `max_rect` từng block, cuộn ngang cục bộ cho bảng & công thức dài).
  - Bố cục trang giấy Xem trước và Trang bắt đầu thuần dọc dùng `outer_margin`, đo `viewport_w` ngoài `ScrollArea::vertical()`.
  - Khung đỉnh 2 tầng (Tab tài liệu chung hàng tiêu đề + thanh công cụ Xuất Word/PDF/MD/HTML/In & Gần đây), thanh bên 2 tab Mục lục/Thư mục, Tìm/Thay thế có đếm `x/y`, Cuộn đồng bộ 2 chiều và Zoom nội dung.
- Chi tiết phát hành: `docs/GHI-CHU-v0.7.8.md`. Bản demo tham chiếu: `docs/demo-v0.7.0.html`.

## Việc đang chờ
1. Mở thử `MarkdownTabs.exe` kiểm tra trực quan thêm với `mau-thu/Test-Xuat-file_v0.6.md` (Sáng/Tối, Chia đôi, xuất DOCX mở Word thật / HTML mở Edge) khi cần đối chiếu xuất file.
- Đã kiểm tra trực quan trên Windows với `Lich-su-chat-DFT-CI_v1.32.md`: trang giấy căn giữa cân đối hai bên, chữ và trích dẫn xuống dòng gọn hoàn toàn trong khung giấy.
