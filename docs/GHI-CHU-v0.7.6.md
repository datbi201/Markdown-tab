# Markdown Tabs v0.7.6 — Rà soát toàn diện & sửa dứt điểm bố cục trang giấy Xem trước

- **Loại bỏ hoàn toàn `ui.horizontal_top`** khỏi trang giấy Xem trước và Trang bắt đầu; chuyển sang bố cục thuần dọc dùng `outer_margin` căn giữa theo `viewport_w` đo bên ngoài `ScrollArea::vertical()`.
- **Khóa chặt `set_width` + `set_max_width` + `TextWrapMode::Wrap`** đồng nhất trên trang giấy, khối mã (`Block::Code`), mục danh sách (`Block::List`) và khối trích dẫn (`Block::Quote`).
- **Giữ `job.wrap.max_width = INFINITY`** kết hợp `Label::wrap_mode(Wrap)` và `break_anywhere` có điều kiện cho chuỗi > 40 ký tự — an toàn cho cả ô bảng hẹp (< 80 px), liên kết nội dòng lẫn các đoạn văn dính chữ dài.
