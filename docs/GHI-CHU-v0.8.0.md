# Markdown Tabs v0.8.0 — Ghi chú phát hành (Changelog)

Ngày phát hành: **2026-12-22**

## 1. Tính năng mới nổi bật

- **Lưu lịch sử tab, khôi phục phiên và lưu riêng kiểu xem cho từng tệp (`session.json`):**
  - Khi mở lại ứng dụng, **tự động khôi phục các tab cũ đang mở dở**; nếu người dùng mở thêm tệp từ Windows Explorer hoặc dòng lệnh thì **ghép thêm** vào phiên hiện tại thay vì đóng mất tab cũ.
  - **Lưu riêng `view type` cho từng tệp (`per_file_state`):** mỗi tệp nhớ độc lập cả **Chế độ xem** (`Soạn thảo` / `Xem trước` / `Chia đôi`) lẫn **Chế độ công thức** (`MathType` / `LaTeX`). Khi chuyển tab hoặc mở lại tệp cũ sẽ tự áp dụng đúng trạng thái của riêng tệp đó.
  - **Lưu lịch sử tab đã đóng giữa các phiên** (`closed`, tối đa **30 tệp**): nhấn `Ctrl+Shift+T` để mở lại kể cả sau khi đã khởi động lại ứng dụng.
  - Nhớ đầy đủ: tab đang chọn (`active_file`), chế độ giao diện (`Sáng` / `Giấy ấm` / `Tối`), màu chủ đạo, font đọc, độ rộng trang, thanh bên, tab thanh bên, thanh công cụ, độ rộng cột Mục lục, tỷ lệ chia đôi, kích thước và vị trí cửa sổ. Tương thích ngược 100% với tệp `session.json` của v0.7.x.
- **Công thức toán học chuẩn MathType & nút chuyển `MathType ⇄ LaTeX`:**
  - Nạp động font toán học serif **`Cambria Math`** sẵn có trên Windows (`cambria.ttc`, dự phòng `DejaVuMathTeXGyre.ttf` và `DejaVuSans` nhúng sẵn) — không nhúng font có bản quyền vào mã nguồn hay `.exe`.
  - Căn giữa công thức đa dòng (`\\`) trong `$$...$$` với giãn dòng thoáng (`0.42 × cỡ chữ`).
  - Nút chuyển **`MathType ⇄ LaTeX`** trên **thanh công cụ**, **thanh trạng thái**, **Bảng lệnh nhanh** và phím tắt **`Alt+M`**.
  - Rê chuột vào từng thẻ công thức trong Xem trước có nút chuyển nhanh **`LaTeX` / `MathType`** và nút **`Chép`** riêng lẻ; bấm vào công thức trong dòng để đổi ngay tại chỗ.
- **Giao diện 2 tầng hiện đại (theo `docs/demo-v0.8.0.html`):**
  - Nhóm **Xuất** có nhãn ngắn rõ nghĩa và nền xanh nhấn nhẹ: **`Word`**, **`PDF`**, **`MD`**, **`HTML`**, **`In`**.
  - Nhóm **Toán & Chèn** nhấn xanh lá nhẹ (`Bảng`, `$x$`, `$$`, `Σ ▾`, nút **`MathType`/`LaTeX`**).
  - Thêm nút **Hoàn tác (`↶`) / Làm lại (`↷`)** nhiều bước thống nhất theo từng tab (tối đa 100 bước cho nút định dạng, chèn mẫu, sửa lỗi, căn bảng, thay thế và gõ chữ).
  - Thêm chế độ đọc **Giấy ấm (`Sepia`)** (chu kỳ nhanh trên nút giao diện: Sáng → Giấy ấm → Tối).
  - Thêm menu **Tùy biến hiển thị**: chọn **Font đọc** (`Inter` / `Segoe UI` / `Times New Roman`), chọn **Độ rộng trang Xem trước** (`Gọn` / `Vừa` / `Rộng`), chọn 4 màu chủ đạo, ẩn/hiện thanh công cụ và thanh bên.
- **Mục lục nâng cấp:**
  - Tự động **tô sáng mục đang đọc** theo vị trí cuộn của khung Xem trước.
  - **Thu gọn / mở rộng nhánh tiêu đề H1–H6** kèm nút thu/mở nhanh trên đầu thanh Mục lục.
- **Bảng lệnh nhanh (`Ctrl+Shift+P`) thế hệ mới:**
  - Tự đặt con trỏ vào ô nhập, hỗ trợ phím mũi tên `↑`/`↓`/`Enter`/`Esc`.
  - Tìm kiếm **không dấu tiếng Việt** (`fold_vi`).
  - Tiền tố **`@`** nhảy tới tiêu đề trong tài liệu, **`:`** nhảy tới số dòng, gõ tên tệp để chuyển tab nhanh.
  - Đầy đủ lệnh chuyển `MathType ⇄ LaTeX`, Sáng/Giấy ấm/Tối, Font đọc, Độ rộng trang, Hoàn tác/Làm lại, Mở lại tab đã đóng.

## 2. Sửa lỗi gốc

- **B1 — Xung đột `Ctrl+Shift+P` / `Ctrl+P`:** gỡ bỏ bộ bắt phím `Ctrl+P` trùng lặp trong `features.rs`, chỉ giữ 1 nơi duy nhất kiểm tra `!shift` — bấm `Ctrl+Shift+P` không còn kích hoạt nhầm lệnh In / mở trình duyệt.
- **B2 — Dấu `$` tiền tệ trong Xuất HTML / PDF:** bổ sung `escape_currency_for_parse` trước khi parse HTML/PDF giống khung Xem trước.
- **B3 — Khối mã bẻ chữ giữa từ:** bỏ ép `break_anywhere = true`; mặc định cuộn ngang cục bộ sạch sẽ và thêm nút **`Ngắt dòng: Bật/Tắt`** ngay trên góc từng khối mã cạnh nút **Sao chép**.
- **B4 — Công thức display trộn lẫn với văn bản:** sửa cờ cứng `disp && false` trong `render_spans`.
- **B5 — Cụm nút phải trên thanh tiêu đề:** thay dự trữ cố định (`320 px` / `515 px`) bằng đo độ rộng thực qua `ctx.data`, chống cắt/lệch nút ở mọi tỷ lệ màn hình (DPI).
- **B9 — Đóng các tab khác:** thông báo rõ số tab chưa lưu được giữ lại an toàn.

## 3. Tổ chức thư mục build & tài liệu

- Chuyển toàn bộ dữ liệu build/kiểm thử/runtime/log sang **`D:\dev\Markdown Tabs\`** (`target\`, `runtime\`, `test-out\`, `screenshots\`, `logs\`).
- Thư mục `My Projects\Markdown Tabs\` chỉ lưu mã nguồn git (`01_REPO_GITHUB\`) và gói release/backup cũ (`03_ONEDRIVE_BACKUP\`).
- Bổ sung bộ tài liệu đầy đủ: `docs/CAU-TRUC-DU-AN.md`, `docs/NHAT-KY-PHAT-TRIEN.md`, `docs/DE-XUAT-CAI-TIEN-v0.8-v1.0.md`, `docs/demo-v0.8.0.html`.

## 4. Kết quả kiểm thử thực tế (2026-12-22)

- Kiểm thử tự động (`cargo test --release`): **43/43 bài đạt** (`0` lỗi, `0` bỏ qua).
- Kiểm tra xuất Word bằng **Microsoft Word thật (COM)** trên `mau-thu/Test-Xuat-file_v0.6.md`: `5` trang, `3` bảng, `9` ảnh nhúng (`InlineShapes`), `22` phương trình Word Equation (`OMaths`).
- Kiểm tra xuất HTML bằng **Microsoft Edge thật**: `22` thẻ `<math>` (khớp 1:1 với Word), `3` bảng, `8` ảnh nhúng `data:image/`.
- Kiểm tra khởi động `D:\dev\Markdown Tabs\runtime\MarkdownTabs.exe`: `stderr`/`stdout` rỗng; chuyển tiếp single-instance IPC bình thường tới phiên cũ đang mở (`PID 43092`).
- *Lưu ý:* Chưa kiểm tra tương tác trực quan trực tiếp từng nút trong cửa sổ **v0.8.0** mới (do máy đang chạy phiên bản cũ đã cài đặt) — khuyến nghị đóng bản cũ và mở thử `D:\dev\Markdown Tabs\runtime\MarkdownTabs.exe` để nghiệm thu trực quan 100%.
