# Bàn giao Markdown Tabs (Handover)

Cập nhật lần cuối: **2026-12-26**.

## Hiện trạng
- **Bản mới nhất: v1.1.0 (Rust native)** — tái thiết kế toàn diện UI/UX cả 6 khu vực trên nền `eframe`/`egui 0.29` theo ngôn ngữ thị giác và chuyển động mượt lấy cảm hứng từ **Fragma-UI** (đã kiểm chứng biên dịch, 56/56 unit test và chụp ảnh nghiệm thu trực quan DPI đầy đủ trên Windows thật ngày 2026-12-26).
- **Phân tách lưu trữ (My Projects chỉ lưu gitcode và releases):**
  - Build, runtime chạy thử, log, ảnh chụp, tệp xuất test: **`D:\dev\Markdown Tabs\`** (`target\`, `runtime\MarkdownTabs.exe`, `test-out\`, `screenshots\`, `logs\`).
  - Mã git: `01_REPO_GITHUB\` (`origin`: `https://github.com/datbi201/Markdown-tab.git`). Đã gỡ bỏ `01_REPO_GITHUB\src-rust\target\`.
  - Gói phát hành: `03_ONEDRIVE_BACKUP\releases\MarkdownTabs-Rust_v1.1.0.zip` (`6.477.106` bytes, 9 tệp, đã cập nhật kèm 2 bản vá xuất PDF & mở thư mục Explorer). Đã gỡ bỏ thư mục `02_LOCAL_RUNTIME\` cũ (`v0.7.10`).
  - Sao lưu mã nguồn cũ: `legacy_versions\MarkdownTabs_Rust_v0.7.10_src` (`23/23`), `v0.8.0_src` (`23/23`), `v0.9.0_src` (`25/25`), `v1.0.0_src` (`26/26`), `v1.0.1_src` (`26/26`).
- **Tổng hợp tính năng mới của v1.1.0:**
  - **Hệ thống design tokens (`src-rust/src/ui_tokens.rs`):** 5 tầng bề mặt cho cả 3 theme (**Sáng** giấy biên tập, **Giấy ấm** Sepia, **Tối Obsidian/Slate**), 4 màu nhấn chuẩn tương phản WCAG AA (`>= 4.5:1`), `smooth_hover`, `smooth_slide`, đổ bóng mềm, `kbd_cap` và `badge_pill`.
  - **Header & Tab:** tab thẻ nổi kèm thanh nhấn trượt, nút `+` luôn ghim cạnh dải tab, ẩn thanh cuộn ngang thừa dưới tab, tự rút gọn nhãn tab phụ và tự cuộn tab đang chọn vào khung nhìn; bộ chuyển chế độ xem pill trượt kiểu **Sliding Tabs**.
  - **Thanh công cụ 2 tầng:** gọn trên 1 hàng kể cả ở 150% DPI, cụm `Toán & Chèn` (gồm `Ω ▾` và `MathType ⇄ LaTeX`) không rớt dòng, phản hồi hover mượt.
  - **Thanh bên (`Mục lục` / `Thư mục`):** gạch chân trượt giữa 2 tab, đường dẫn dọc cấp H2+, giữ nguyên lớp nền phía sau chữ (`Shape::Noop`).
  - **Xem trước & Bảng/Mã/Callout:** trang giấy nổi bóng mềm, khối mã có header badge ngôn ngữ & nút `Sao chép` báo `Đã chép ✓`, bảng phân biệt nền tiêu đề + sọc dịu, Callout có viền mảnh đồng màu.
  - **Thanh trạng thái, Bảng lệnh nhanh, Welcome & Hộp thoại xuất file:** huy hiệu `● Đã lưu` / `● Chưa lưu`, nút pill `MathType` / `Wrap` / `Đồng bộ`, cụm Zoom `− 120% +`; Bảng lệnh nhanh `540 px` nền mờ; Trang bắt đầu với 3 thẻ thao tác nhanh & tệp gần đây; hộp thoại Xuất Word & Xuất hàng loạt gọn gàng theo thẻ.
- **Nền tảng giữ nguyên từ v1.0.1 / v1.0.0 / v0.9.0 / v0.8.0:**
  - Hộp thoại tùy chọn xuất Word (`.docx` OMML), PDF sạch headless (Edge/Chrome), HTML độc lập (mục lục nổi, 3 theme, `MathType ⇄ LaTeX`), xuất hàng loạt (`Lô…`), Callout 5 loại, dán ảnh/Excel, bảng ký hiệu `Ω`, tô màu mã 8 ngôn ngữ, Lightbox, cây thư mục đa cấp, khôi phục phiên & Undo/Redo 100 bước.
- **Bằng chứng kiểm thử thực tế (2026-12-26):**
  - **Bản vá nút mở thư mục Explorer (2026-12-26):** sửa lỗi nút `"Mở thư mục kết quả"` (và `"Mở thư mục trong Explorer"` ở thanh bên) do `reveal_in_explorer` cũ luôn dùng `/select,` kèm đuôi `\.` và để Rust bọc cả `/select,` vào ngoặc kép khi đường dẫn có khoảng trắng. Đã sửa `src-rust/src/features.rs` và `src-rust/src/workspace.rs` (mở thẳng thư mục bằng `explorer "<dir>"`, dùng `raw_arg` `/select,"<file>"` cho tệp, chuẩn hóa đường dẫn bỏ `\\?\` / `\.`), thêm kiểm thử `normalize_explorer_path_cleans_dot_and_slashes`. `cargo test --release`: **59/59 đạt** (`1.87s`), `cargo build --release`: hoàn tất (`20.00s`, `0` cảnh báo mới). Đã cập nhật `D:\dev\Markdown Tabs\runtime\MarkdownTabs.exe`, bản cài `%LOCALAPPDATA%\Programs\Markdown Tabs\MarkdownTabs.exe` (`14.216.192` bytes, SHA-256 `8304150FF14B5FD2EC3D62FA6B97ED3E00060A6582C671A6B7A47B6CCF153421`) và gói zip phát hành `MarkdownTabs-Rust_v1.1.0.zip` (`6.477.106` bytes); đã cập nhật `README.md` và ảnh chụp `docs/v1.1.0-*.png` (gỡ `docs/0.7.3-*.png`).
  - **Bản vá xuất PDF sạch (2026-12-26):** sửa lỗi `Xuất hàng loạt` / `PDF` báo `"Không tạo được tệp PDF đầu ra."` khi mở app từ Explorer (Edge trả mã thoát `0` sau ~21–35 ms rồi giao tiến trình con tạo PDF nền, khiến bản cũ xóa ngay HTML tạm). Đã sửa `src-rust/src/export.rs` (ưu tiên Chrome đồng bộ, dự phòng Edge, xuất qua tệp tạm ASCII duy nhất + chờ hoàn tất `%PDF-...%%EOF` ổn định kích thước rồi mới chép sang đích, tự dọn thư mục tạm cũ >5 phút), thêm 2 kiểm thử mới và kiểm chứng cả 3 tệp mẫu qua Explorer với cả Chrome lẫn Edge (`6/6 OK`). `cargo test --release`: **58/58 đạt** (`2.20s`), `cargo build --release`: hoàn tất (`20.36s`, `0` cảnh báo mới). Người dùng đã xác nhận xuất PDF thành công trên bản đã cài.
  - `cargo test --release`: **56/56 bài đạt** (`1.19s`, `3` cảnh báo cũ không đổi, `D:\dev\Markdown Tabs\logs\test-v1.1.0.log`).
  - `cargo build --release`: hoàn tất (`21.72s`, `7` cảnh báo cũ, `0` cảnh báo mới, `D:\dev\Markdown Tabs\logs\build-v1.1.0.log`).
  - `MarkdownTabs.exe`: **`14.242.304` bytes** tại `D:\dev\Markdown Tabs\runtime\MarkdownTabs.exe`.
  - Gói phát hành: **`6.483.989` bytes** (`03_ONEDRIVE_BACKUP\releases\MarkdownTabs-Rust_v1.1.0.zip`, 9 tệp).
  - Kiểm chứng PDF sạch: `D:\dev\Markdown Tabs\test-out\Test-v1.1.0-Clean.pdf` (`45.098` bytes).
  - Ảnh nghiệm thu DPI thực tế trên Windows: `D:\dev\Markdown Tabs\screenshots\` (`v1.1.0-final-light.png`, `v1.1.0-final-code-light.png`, `v1.1.0-final-dark.png`, `v1.1.0-palette-v2.png`, `v1.1.0-welcome-v2.png`, `v1.1.0-tabstrip-final.png`).
- **Bộ tài liệu:**
  - Changelog v1.1.0: `docs/GHI-CHU-v1.1.0.md` (kèm `v1.0.1`, `v1.0.0`, `v0.9.0`, `v0.8.0`)
  - Cấu trúc dự án: `docs/CAU-TRUC-DU-AN.md`
  - Nhật ký phát triển: `docs/NHAT-KY-PHAT-TRIEN.md`

## Ghi chú môi trường & việc còn lại (nếu cần)
1. **Toolchain Windows:** máy này dùng `rustc 1.100.0 (x86_64-pc-windows-msvc)` nên `src-rust/.cargo/config.toml` (MinGW gnu linker) đang được giữ tạm ở `config.toml.bak` cục bộ; không đưa thay đổi đó vào commit v1.1.0.
2. **Đồng bộ git (`desktop.ini`):** trong `.git/refs/` có vài tệp `desktop.ini` do Google Drive đồng bộ làm `git fetch` báo lỗi `bad object refs/desktop.ini`; chưa tự ý xóa tệp trong `.git/` để tránh ảnh hưởng đồng bộ.
3. **Hạng mục đã tạm hoãn** (mở rộng sau nếu cần): lịch tự động kiểm tra build/test (`/automation`), sơ đồ Mermaid, hiển thị thẻ YAML Frontmatter, chọn tệp mẫu `.docx` template riêng.
