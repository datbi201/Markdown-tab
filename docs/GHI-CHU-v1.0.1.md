# Markdown Tabs v1.0.1 — Ghi chú phát hành (Changelog)

Ngày phát hành: **2026-12-23**

Bản **1.0.1** tập trung khắc phục 3 lỗi hiển thị giao diện do người dùng phản hồi trên ảnh chụp màn hình bản `v1.0.0`, đồng thời làm dịu màu sọc xen kẽ của bảng Xem trước.

## 1. Các lỗi giao diện đã sửa

1. **Mục lục bên trái — vùng tô sáng mục đang đọc che mất chữ:**
   - **Nguyên nhân:** hình nền tô sáng và thanh nhấn bên trái được vẽ *sau* dòng tiêu đề nên đè kín chữ.
   - **Khắc phục:** giữ chỗ lớp nền (`Shape::Noop`) *trước* khi vẽ nhãn chữ rồi mới điền màu phía sau. Đồng thời đổi sang sắc độ dịu trong suốt (`12%` nền sáng / `22%` nền tối), giữ thanh dọc `3 px` bên trái và tăng độ tương phản chữ để dễ đọc trên cả 3 giao diện Sáng, Giấy ấm (Sepia) và Tối.
2. **Thanh công cụ Xuất (`Word`, `PDF`, `MD`, `HTML`, `In`, `Lô…`) — nút dính sát và thiếu phản hồi di chuột:**
   - **Nguyên nhân:** các nút được đặt sát nhau (`2 px`) không có khung viền riêng bên trong một dải màu phẳng duy nhất.
   - **Khắc phục:** tách từng nút thành thẻ độc lập có khoảng cách (`5 px`), viền bo góc (`6.5 px`), hiệu ứng đổi nền/viền khi di chuột và con trỏ bàn tay (`PointingHand`). Áp dụng cùng kiểu phản hồi cho nút chuyển `MathType ⇄ LaTeX`.
3. **Nút bảng ký hiệu `Ω ▾` — mất biểu tượng, chỉ thấy mũi tên:**
   - **Nguyên nhân:** hàm vẽ nút menu biểu tượng (`icon_menu_impl`) chưa xử lý tiền tố chữ (`text:Ω`).
   - **Khắc phục:** bổ sung nhánh vẽ ký tự trực tiếp cho tiền tố `text:` căn giữa bên trái mũi tên thả xuống; font `InterSemiBold` đã có chuỗi fallback sang `DejaVuSans-Bold` đầy đủ ký tự Hy Lạp `Ω`.
4. **Sọc xen kẽ trong bảng Xem trước (bổ sung):**
   - Thu gọn đệm dọc nền sọc từ `2 px` xuống `1 px` và đổi sang màu phủ mờ nhẹ theo từng giao diện (Sáng / Giấy ấm / Tối) để chữ trong bảng rõ nét và thoáng mắt hơn.

## 2. Kết quả kiểm thử thực tế (2026-12-23)

- **`cargo test --release`:** **53/53 bài đạt** (`0` lỗi, `0` bỏ qua, `1.13s`, `3` cảnh báo cũ không đổi) — log tại `D:\dev\Markdown Tabs\logs\test-v1.0.1.log`.
- **`cargo build --release`:** hoàn tất (`21.87s`), log tại `D:\dev\Markdown Tabs\logs\build-v1.0.1.log`.
- **Tệp chạy thử:** `D:\dev\Markdown Tabs\runtime\MarkdownTabs.exe` (`14.129.152` bytes).
- **Gói phát hành:** `03_ONEDRIVE_BACKUP\releases\MarkdownTabs-Rust_v1.0.1.zip`.
- **Sao lưu mã nguồn trước khi sửa:** `03_ONEDRIVE_BACKUP\legacy_versions\MarkdownTabs_Rust_v1.0.0_src` (`26/26` tệp).
- **Lưu ý nghiệm thu trực quan:** do phiên bản cũ đang chạy nền trên Windows (cơ chế single-instance IPC chuyển tiếp tệp về tiến trình đang mở), chưa chụp tương tác trực tiếp cửa sổ `v1.0.1` mới. Cần đóng cửa sổ bản cũ và mở `D:\dev\Markdown Tabs\runtime\MarkdownTabs.exe` (hoặc cài từ gói `MarkdownTabs-Rust_v1.0.1.zip`) để xác nhận trực quan 3 vị trí vừa sửa.
