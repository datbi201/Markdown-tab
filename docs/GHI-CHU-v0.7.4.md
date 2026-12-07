# Markdown Tabs v0.7.4 — Sửa lỗi tràn lề phải trang Xem trước

- **Khóa chặt chiều rộng tối đa (`set_max_width`)** trên trang giấy Xem trước, khối trích dẫn (`Block::Quote`) và mục danh sách (`Block::List`) để không một phần tử con nào kéo phình toàn bộ tài liệu sang mép phải.
- **Tự động bẻ dòng có điều kiện (`break_anywhere`)** cho mọi đoạn văn, tiêu đề và liên kết có chứa chuỗi không khoảng trắng dài trên 40 ký tự (URL dài, đường dẫn tệp, mã SHA-256, đoạn văn bản bị dính chữ), trong khi văn bản tiếng Việt thông thường vẫn xuống dòng tự nhiên theo ranh giới từ.
