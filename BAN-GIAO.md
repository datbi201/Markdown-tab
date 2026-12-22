# Bàn giao Markdown Tabs (Handover)

Cập nhật lần cuối: **2026-12-22**.

## Hiện trạng
- **Bản mới nhất: v0.9.0 (Rust native)**, build & kiểm thử ngày 2026-12-22.
- **Phân tách lưu trữ:**
  - Build, runtime chạy thử, log, ảnh chụp, tệp xuất test: **`D:\dev\Markdown Tabs\`** (`target\`, `runtime\MarkdownTabs.exe`, `test-out\`, `screenshots\`, `logs\`).
  - Mã git: `01_REPO_GITHUB\` (`origin`: `https://github.com/datbi201/Markdown-tab.git`).
  - Gói phát hành: `03_ONEDRIVE_BACKUP\releases\MarkdownTabs-Rust_v0.9.0.zip`.
  - Sao lưu mã nguồn cũ: `03_ONEDRIVE_BACKUP\legacy_versions\MarkdownTabs_Rust_v0.7.10_src` (`23/23` tệp) và `MarkdownTabs_Rust_v0.8.0_src` (`23/23` tệp).
- **Đã hoàn tất trong v0.9.0 (kế thừa toàn bộ v0.8.0):**
  1. **Dán ảnh & Excel (`Ctrl+V`):** ảnh clipboard tự lưu PNG vào `assets/`; bảng Excel/Word TSV tự chuyển thành bảng Markdown.
  2. **Bảng ký hiệu `Ω` (3 tab):** Hy Lạp, Toán tử, Đơn vị kỹ thuật ăn mòn (`°C`, `mm/yr`, `mpy`, `mV`, `V_CSE`, `MPa`, `µm`, `Ω·cm`, `‰`…).
  3. **Menu bảng trực quan:** Thêm/Xóa hàng & cột, Căn chỉnh đẹp dấu `|`.
  4. **Soạn thảo thông minh:** tô sáng dòng hiện tại, tự tiếp nối danh sách/checkbox khi `Enter`, `Tab`/`Shift+Tab` thụt/giảm thụt lề, xem thử công thức nổi khi con trỏ nằm trong `$...$` / `$$...$$`.
  5. **Callout (`NOTE`, `TIP`, `IMPORTANT`, `WARNING`, `CAUTION`):** đồng bộ đẹp cả **Xem trước**, **HTML/PDF** và **Word DOCX** (bảng 1 ô nền màu + thanh viền trái).
  6. **Tô màu cú pháp nội bộ (`syntax.rs`):** Python, Bash/PowerShell, SQL, JSON, YAML/TOML, Rust, HTML/CSS/JS/TS, LaTeX (tự đổi theo Sáng / Sepia / Tối + xuất HTML).
  7. **Tương tác Xem trước:** tick ô công việc `- [ ]`/`- [x]` đồng bộ ngược vào Markdown (có Undo); bấm ảnh mở **Lightbox** phóng to/thu nhỏ (`Esc` đóng).
  8. **Cây thư mục đa cấp + Tìm xuyên thư mục** (không dấu tiếng Việt, nhảy thẳng tới tệp & dòng, tạo tệp mới, mở Explorer).
  9. **Quản lý tab nâng cao:** **kéo thả đổi thứ tự**, **ghim tab** (lưu phiên), menu chuột phải (*Đổi tên tệp…*, *Mở thư mục chứa tệp*, *Đóng các tab bên phải*).
- **Bằng chứng kiểm thử thực tế:**
  - `cargo test --release`: **50/50 bài đạt** (`0.56s`, `D:\dev\Markdown Tabs\logs\test-v0.9.0-final.log`).
  - `Test-Xuat-file_v0.9.0.docx` kiểm bằng **Word COM thật**: `5` trang, `3` bảng, `9` `InlineShapes`, `22` `OMaths`.
  - `Test-v0.9.0-Callout-Syntax.docx` kiểm bằng **Word COM thật**: `1` trang, `5` bảng (đủ 5 Callout), `1` `OMaths`.
  - `Test-v0.9.0-Callout-Syntax.html` kiểm bằng **Edge thật**: đủ 5 Callout, tô màu Python & SQL, bảo vệ `$` tiền tệ (`currency_ok=True`) (`D:\dev\Markdown Tabs\screenshots\callout-syntax-v0.9.0.png`).
  - `MarkdownTabs.exe`: `13.967.360` bytes tại `D:\dev\Markdown Tabs\runtime\MarkdownTabs.exe`.
- **Bộ tài liệu đầy đủ:**
  - Changelog: `docs/GHI-CHU-v0.9.0.md` (và `docs/GHI-CHU-v0.8.0.md`)
  - Cấu trúc dự án: `docs/CAU-TRUC-DU-AN.md`
  - Nhật ký phát triển: `docs/NHAT-KY-PHAT-TRIEN.md`
  - Thiết kế v0.8–v1.0: `docs/DE-XUAT-CAI-TIEN-v0.8-v1.0.md`
  - Demo tham chiếu: `docs/demo-v0.8.0.html`

## Việc đang chờ (chặng cuối: v1.0.0)
1. **Nghiệm thu trực quan trên Windows thật:** đóng bản cũ đang chạy và mở `D:\dev\Markdown Tabs\runtime\MarkdownTabs.exe` để kiểm tra thực tế dán ảnh `Win+Shift+S` → `Ctrl+V`, dán bảng Excel, bảng ký hiệu `Ω`, cây thư mục, kéo thả/ghim tab, Callout, Lightbox và tick ô công việc.
2. **Triển khai v1.0.0 (theo `docs/DE-XUAT-CAI-TIEN-v0.8-v1.0.md`):**
   - Hộp thoại **Tùy chọn xuất Word (`.docx`)** (A4/Letter, dọc/ngang, font, cỡ chữ, giãn dòng, lề, tự đánh số mục `1., 1.1.`, Mục lục tự động, Header/Footer + số trang).
   - **Xuất PDF sạch** trực tiếp qua Edge/Chrome headless (`--no-pdf-header-footer`, có dự phòng mở trình duyệt).
   - **HTML độc lập nâng cao** (Mục lục nổi bên trái, 3 theme Sáng/Giấy ấm/Tối, nút chuyển `MathType ⇄ LaTeX`, nút sao chép khối mã).
   - **Xuất hàng loạt** nhiều tab hoặc cả thư mục ra DOCX/PDF/HTML.
   - Dọn cảnh báo `float_literal_f32_fallback` (`1.0` → `1.0_f32`) của Rust 1.97.1.
