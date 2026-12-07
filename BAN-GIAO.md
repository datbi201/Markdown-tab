# Bàn giao Markdown Tabs

Cập nhật lần cuối: 2026-12-07.

## Hiện trạng
- **Bản mới nhất: v0.7.7 (Rust native)**, làm ngày 2026-12-07.
- Sửa gốc lỗi trang giấy Xem trước bị kéo phình quá lề phải khi tài liệu chứa nhiều ký hiệu tiền tệ `$`:
  1. Thoát dấu `$` tiền tệ an toàn trên bản sao (`escape_currency_for_parse`) trước khi phân tích AST bằng `pulldown-cmark`, không sửa `doc.text`, giữ nguyên `**bold**` và giữ nguyên công thức toán thật (`$x^2$`, `$1+2=3$`, `$$...$$`).
  2. Cô lập `max_rect` từng block trong `render_blocks` (`allocate_ui_with_layout`) và khóa `max_width` trong `render_spans` (`horizontal_wrapped`) để một phần tử quá khổ không làm phình các đoạn văn bản khác.
  3. Bọc `ScrollArea::horizontal()` cục bộ cho `Block::Table` và `show_math` khi bề rộng vượt `avail_w`.
  4. Kiểm `long_tok` trên chuỗi ghép toàn đoạn trong `spans_to_job`; bổ sung unit test `currency_dollars_not_parsed_as_inline_math` và `preview_layout_never_overflows_viewport`.
- Nền tảng giao diện v0.7.x (từ v0.7.6 trở về trước):
  - Bố cục trang giấy Xem trước và Trang bắt đầu thuần dọc dùng `outer_margin`, đo `viewport_w` ngoài `ScrollArea::vertical()`.
  - Khung đỉnh 2 tầng (Tab tài liệu chung hàng tiêu đề + thanh công cụ Xuất Word/PDF/MD/HTML/In & Gần đây), thanh bên 2 tab Mục lục/Thư mục, Tìm/Thay thế có đếm `x/y`, Cuộn đồng bộ 2 chiều và Zoom nội dung.
- Chi tiết phát hành: `docs/GHI-CHU-v0.7.7.md`. Bản demo tham chiếu: `docs/demo-v0.7.0.html`.

## Việc đang chờ
1. Mở thử `MarkdownTabs.exe` kiểm tra trực quan thêm với `mau-thu/Test-Xuat-file_v0.6.md` (Sáng/Tối, Chia đôi, xuất DOCX mở Word thật / HTML mở Edge) khi cần đối chiếu xuất file.
- Đã kiểm tra trực quan trên Windows với `Lich-su-chat-DFT-CI_v1.32.md`: trang giấy căn giữa cân đối hai bên, chữ và trích dẫn xuống dòng gọn hoàn toàn trong khung giấy.
