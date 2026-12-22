# Markdown Tabs v0.9.0 — Ghi chú phát hành (Changelog)

Ngày phát hành: **2026-12-22**

## 1. Tính năng mới nổi bật

- **Dán ảnh & dán bảng Excel/Word trực tiếp (`Ctrl+V`):**
  - Khi clipboard chứa ảnh chụp màn hình (`Win+Shift+S` hoặc sao chép ảnh), tự động lưu PNG vào thư mục **`assets/`** cạnh tệp `.md` (hoặc `%TEMP%\MarkdownTabs\assets` nếu tệp chưa lưu) và chèn cú pháp `![ảnh dán](assets/...)` ngay tại con trỏ.
  - Khi clipboard chứa dữ liệu bảng dạng TSV từ **Excel / Word**, tự nhận diện và chuyển thành **bảng Markdown chuẩn** (kèm dòng phân cách `| --- |`).
- **Menu chỉnh sửa bảng trực quan (nút `Bảng ▾`):**
  - Chèn bảng mẫu, **+ Thêm hàng phía dưới**, **− Xóa hàng hiện tại**, **+ Thêm cột bên phải**, **− Xóa cột cuối**, và **Căn chỉnh đẹp dấu `|`**. Mọi thao tác đều đi qua lịch sử Hoàn tác (`Undo/Redo`).
- **Bảng ký hiệu kỹ thuật (`Ω ▾`):**
  - Kích hoạt bảng ký hiệu với **3 nhóm**: **Hy Lạp** (`α β γ δ ε θ λ μ ρ σ τ φ ω Δ Σ Ω…`), **Toán tử** (`± × ÷ ≤ ≥ ≠ ≈ ≡ ∞ ∑ ∏ ∫ √ ∂ ∇…`), và **Đơn vị kỹ thuật / ăn mòn** (`°C`, `°F`, `mm/yr`, `mpy`, `mV`, `V_CSE`, `MPa`, `bar`, `kPa`, `µm`, `Ω·cm`, `‰`, `N/mm²`, `Ø`, `kg/m³`, `m³/h`, `≤0.8`, `±5%`).
- **Soạn thảo thông minh (bật/tắt trong menu Tùy biến hiển thị, lưu vào `session.json`):**
  - **Tô sáng nhẹ dòng hiện tại** trong khung Soạn thảo.
  - **Tự tiếp nối danh sách** (`- `, `* `, `1. `, `- [ ] `) khi nhấn `Enter`; nhấn `Enter` trên dòng đánh dấu rỗng tự thoát danh sách.
  - **`Tab` / `Shift+Tab`** thụt / giảm thụt lề 2 dấu cách cho dòng hoặc vùng đang chọn.
  - **Xem thử công thức dạng nổi** ở góc dưới phải khung Soạn thảo khi con trỏ nằm trong `$...$` hoặc `$$...$$`.
- **Khối cảnh báo / ghi chú (`Callout / Alerts`) đồng bộ cả 3 đường:**
  - Hỗ trợ 5 chuẩn GitHub: `> [!NOTE]`, `> [!TIP]`, `> [!IMPORTANT]`, `> [!WARNING]`, `> [!CAUTION]`.
  - Hiển thị có biểu tượng, tiêu đề đậm, nền màu nhẹ và vạch dọc màu trên **Xem trước**, **HTML/PDF** và **Word DOCX** (dựng thành bảng 1 ô viền trái dày + nền màu).
  - Bổ sung menu chèn nhanh Callout ngay dưới nút **Trích dẫn `▾`**.
- **Tô màu cú pháp khối mã nguồn (`syntax.rs`, chạy nội bộ không cần mạng):**
  - Hỗ trợ **Python**, **Bash/PowerShell**, **SQL**, **JSON**, **YAML/TOML**, **Rust**, **HTML/CSS/JS/TS**, **LaTeX** với bảng màu tự thích ứng cho **Sáng / Giấy ấm (Sepia) / Tối** và xuất kèm **HTML**.
- **Tương tác trực tiếp trên Xem trước:**
  - **Tick ô công việc (`- [ ]` / `- [x]`)** ngay trên khung Xem trước, tự cập nhật đúng dòng trong tệp Markdown gốc (bỏ qua khối code) và ghi vào lịch sử Hoàn tác.
  - **Phóng to ảnh (`Lightbox`):** bấm vào bất kỳ ảnh nào trong khung Xem trước để mở lớp phủ toàn cửa sổ, có nút `−` / `100%` / `+`, xem đường dẫn ảnh, bấm nền mờ hoặc `Esc` để đóng.
- **Cây thư mục đa cấp & Tìm chữ xuyên thư mục (`Thư mục` bên trái):**
  - Mở rộng / thu gọn thư mục con (tự bỏ qua `.git`, `target`, `node_modules`).
  - Nút **`+`** tạo tệp `.md` mới ngay trong thư mục hiện tại và nút **`↗`** mở thư mục trong File Explorer.
  - Ô **Tìm chữ xuyên thư mục** (không dấu tiếng Việt): hiện tệp, số dòng và đoạn trích; bấm vào mở tệp và nhảy thẳng tới dòng đó.
- **Quản lý tab nâng cao:**
  - **Ghim / Bỏ ghim tab** (tab ghim luôn nằm đầu dải, thu gọn, lưu vào `session.json`, không bị đóng khi chọn *Đóng các tab khác / bên phải*).
  - **Kéo thả đổi thứ tự tab** trực tiếp trên thanh tab.
  - Menu chuột phải đầy đủ: *Ghim/Bỏ ghim*, *Đổi tên tệp…* (hộp thoại đổi tên trực tiếp trên đĩa và giữ nguyên trạng thái `view type`), *Mở thư mục chứa tệp*, *Sao chép đường dẫn*, *Đóng tab*, *Đóng các tab khác*, *Đóng các tab bên phải*.

## 2. Cấu trúc module mới

- `src-rust/src/syntax.rs` — Bộ tokenizer & tô màu cú pháp nội bộ cho egui và HTML.
- `src-rust/src/workspace.rs` — Callout, dán ảnh `assets/` & bảng Excel TSV, tick task, soạn thảo thông minh, chỉnh sửa bảng Markdown, cây thư mục đa cấp, tìm xuyên thư mục và mở Explorer.
- Thêm feature `image-data` cho `arboard = "3"` trong `Cargo.toml`.

## 3. Kết quả kiểm thử thực tế (2026-12-22)

- **`cargo test --release`:** **50/50 bài đạt** (`0` lỗi, `0` bỏ qua, `0.56s`) — gồm **7 bài kiểm thử mới** cho `syntax.rs`, `workspace.rs` và xuất Callout/Syntax HTML.
- **Microsoft Word thật (COM):**
  - `mau-thu/Test-Xuat-file_v0.6.md` → `Test-Xuat-file_v0.9.0.docx`: `5` trang, `3` bảng, `9` `InlineShapes`, `22` `OMaths`.
  - Mẫu Callout + Syntax (`Test-v0.9.0-Callout-Syntax.docx`): `1` trang, `5` bảng (đủ 5 Callout), `1` `OMaths`.
- **Microsoft Edge thật:**
  - `Test-v0.9.0-Callout-Syntax.html` (`D:\dev\Markdown Tabs\screenshots\callout-syntax-v0.9.0.png`): hiển thị sắc nét đủ 5 Callout, tô màu cú pháp Python & SQL, bảo vệ dấu `$` tiền tệ (`currency_ok=True`) và MathML bên trong Callout.
- **Lưu ý:** Chưa thao tác trực quan trực tiếp từng nút bên trong cửa sổ `MarkdownTabs.exe` v0.9.0 (bạn mở `D:\dev\Markdown Tabs\runtime\MarkdownTabs.exe` sau khi đóng bản cũ để nghiệm thu thực tế trên Windows).
