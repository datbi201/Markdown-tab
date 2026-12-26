# Markdown Tabs v1.1.0 — Ghi chú phát hành (Changelog)

Ngày phát hành: **2026-12-26**

Bản **1.1.0** tái thiết kế toàn diện giao diện và trải nghiệm người dùng (UI/UX) trên nền **Rust native (`eframe`/`egui 0.29`)** lấy cảm hứng thiết kế và chuyển động mượt từ **Fragma-UI** (thanh trượt pill, thẻ nổi viền tóc, phân tầng bề mặt, tương phản chuẩn WCAG AA ≥ 4.5:1), giữ nguyên tốc độ khởi động tức thì và gói `.exe` đơn.

## 1. Các thay đổi giao diện & trải nghiệm chính

1. **Hệ thống design tokens & chủ đề mới (`src-rust/src/ui_tokens.rs`):**
   - Nâng cấp cả 3 giao diện đọc theo 5 tầng bề mặt rõ ràng: **Sáng** (Giấy biên tập), **Giấy ấm** (Sepia dịu mắt) và **Tối Obsidian/Slate**.
   - Tinh chỉnh 4 màu nhấn có độ tương phản đạt chuẩn `>= 4.5:1`: **Xanh kỹ thuật**, **Ngọc lục bảo**, **Hổ phách ấm**, **Tím Indigo** (kiểm chứng bằng unit test `palette_text_contrast_meets_wcag_aa`).
   - Bổ sung chuyển động mượt: `smooth_hover` (`~130 ms`), `smooth_slide` (thanh trượt kiểu `SlidingTabs`), đổ bóng mềm cho trang giấy và hộp thoại nổi, huy hiệu phím tắt (`kbd_cap`) và nhãn trạng thái (`badge_pill`).
2. **Thanh tiêu đề & tab tài liệu:**
   - Logo `[M]` bo tròn có phản hồi hover; tab tài liệu dạng thẻ nổi kèm thanh nhấn xanh trượt mượt bên dưới tab đang chọn, chấm cam báo chưa lưu, nút `+` luôn ghim cố định bên cạnh dải tab.
   - Ẩn thanh cuộn ngang thừa dưới dải tab, tự cuộn tab đang chọn vào khung nhìn và tự rút gọn nhãn tab phụ khi mở từ 3 tab trở lên.
   - Bộ chuyển chế độ xem (**Soạn thảo | Xem trước | Chia đôi**) kiểu **Sliding Tabs** có viên pill nổi trượt mượt.
   - Nút **Bảng lệnh nhanh** dạng pill có gợi ý phím tắt `Ctrl⇧P`; menu tùy biến hiển thị dùng chấm màu swatch trực quan.
3. **Thanh công cụ 2 tầng tinh gọn:**
   - Đưa toàn bộ nhóm nút (**Tệp**, **Xuất**, **Hoàn tác/Làm lại**, **Định dạng**, **Toán & Chèn**, **Công cụ**) về **một hàng duy nhất**, khóa nhóm `Toán & Chèn` (gồm `Ω ▾` và `MathType ⇄ LaTeX`) không rớt dòng trên màn hình Windows 150% DPI.
   - Mọi nút biểu tượng và thẻ Xuất (`Word`, `PDF`, `MD`, `HTML`, `In`, `Lô…`) đều có hiệu ứng hover mượt và con trỏ bàn tay.
4. **Thanh bên (Mục lục / Thư mục):**
   - Thanh gạch chân trượt mượt giữa tab `Mục lục` và `Thư mục`.
   - Mục lục giữ đúng lớp nền phía sau chữ (`Shape::Noop`), thêm đường dẫn dọc tinh tế cho cấp H2+ và hiệu ứng hover mượt.
5. **Khung Xem trước, khối mã, bảng & Callout:**
   - Trang giấy nổi có đổ bóng mềm và viền tóc trên nền canvas.
   - Khối mã nguồn có thanh tiêu đề riêng với nhãn ngôn ngữ dạng pill, nút `Ngắt dòng` và `Sao chép` (đổi sang `Đã chép ✓` khi bấm).
   - Bảng có nền tiêu đề phân biệt nhẹ, đường kẻ mảnh và sọc xen kẽ dịu; Callout có viền mảnh đồng màu thanh nhấn trái.
6. **Thanh trạng thái, Bảng lệnh nhanh, Trang bắt đầu & Hộp thoại xuất file:**
   - Thanh trạng thái hiển thị huy hiệu `● Đã lưu` / `● Chưa lưu`, nút chuyển `MathType` / `Wrap` / `Đồng bộ` dạng pill và cụm thu phóng `− 120% +` gọn gàng.
   - **Bảng lệnh nhanh (`Ctrl+Shift+P`)** làm lại thành thẻ nổi `540 px` căn giữa trên nền mờ, có thanh chọn xanh bên trái, phím tắt monospace và chân hướng dẫn.
   - **Trang bắt đầu (Welcome)** thiết kế dạng thẻ trung tâm với logo, 3 thẻ thao tác nhanh và danh sách tệp gần đây hiện đại.
   - **Hộp thoại Xuất Word (`.docx`)** & **Xuất hàng loạt** gom nhóm trong thẻ bề mặt sạch sẽ, nút hành động chính nổi bật.

## 2. Kết quả kiểm thử & dọn lưu trữ (2026-12-26)

- **`cargo test --release`:** **56/56 bài đạt** (`0` lỗi, `0` bỏ qua, `1.19s`, gồm `3` bài test mới cho `ui_tokens`; `3` cảnh báo cũ không đổi) — log tại `D:\dev\Markdown Tabs\logs\test-v1.1.0.log`.
- **`cargo build --release`:** hoàn tất (`21.72s`, `7` cảnh báo cũ, `0` cảnh báo mới) — log tại `D:\dev\Markdown Tabs\logs\build-v1.1.0.log`.
- **Tệp chạy thử:** `D:\dev\Markdown Tabs\runtime\MarkdownTabs.exe` (`14.242.304` bytes).
- **Sao lưu mã nguồn cũ:** `03_ONEDRIVE_BACKUP\legacy_versions\MarkdownTabs_Rust_v1.0.1_src` (`26/26` tệp).
- **Kiểm chứng trực quan trên Windows thật:** đã mở `D:\dev\Markdown Tabs\runtime\MarkdownTabs.exe` với `mau-thu/Test-Xuat-file_v0.6.md` và chụp ảnh nghiệm thu DPI đầy đủ tại `D:\dev\Markdown Tabs\screenshots\` (giao diện Sáng, Tối Obsidian, Bảng lệnh nhanh, Trang bắt đầu và khối mã Python/công thức).
- **Tệp xuất kiểm chứng PDF sạch:** `D:\dev\Markdown Tabs\test-out\Test-v1.1.0-Clean.pdf` (`45.098` bytes).
- **Dọn thư mục `My Projects\Markdown Tabs`:** đã gỡ `01_REPO_GITHUB\src-rust\target` và `02_LOCAL_RUNTIME\` cũ (bản `v0.7.10`); toàn bộ vùng build/runtime/log/ảnh chụp đặt tại `D:\dev\Markdown Tabs\`.
