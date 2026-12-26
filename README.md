# Markdown Tabs

Trình xem và soạn thảo Markdown nhiều tab **native trên Windows**, viết bằng Rust (`eframe`/`egui 0.29`). Ứng dụng được tối ưu cho tài liệu kỹ thuật: hiển thị công thức toán LaTeX hoàn toàn offline, sửa lỗi font tiếng Việt cũ (TCVN3, VNI, Symbol/MathType) và xuất Word (`.docx` OMML), PDF sạch headless và HTML độc lập.

> **Phiên bản hiện tại:** `v1.1.0` · **Nền tảng:** Windows 64-bit (`x86_64-pc-windows-msvc`) · **Bản quyền:** MIT

## Tính năng nổi bật

- **Giao diện v1.1.0 hiện đại (lấy cảm hứng Fragma-UI):** 3 chủ đề đọc **Sáng** (Giấy biên tập), **Giấy ấm** (Sepia) và **Tối Obsidian/Slate** với 5 tầng bề mặt rõ ràng, 4 màu nhấn đạt tương phản WCAG AA (`>= 4.5:1`), thanh tab thẻ nổi kèm thanh nhấn trượt, bộ chuyển chế độ xem pill trượt (**Soạn thảo** / **Xem trước** / **Chia đôi**) và hiệu ứng hover mượt.
- **Thanh công cụ 2 tầng gọn trên 1 hàng:** Đầy đủ cụm **Tệp**, **Xuất** (`Word`, `PDF`, `MD`, `HTML`, `In`, `Lô…`), **Hoàn tác/Làm lại** (100 bước), **Định dạng**, **Toán & Chèn** (bảng ký hiệu `Ω`, nút chuyển **`MathType ⇄ LaTeX`**) và **Công cụ**.
- **Xem trước & Soạn thảo kỹ thuật đầy đủ:**
  - Trang giấy nổi bóng mềm trên nền canvas; hỗ trợ **Callout 5 loại**, **ảnh + Lightbox**, **bảng căn lề** (dán thẳng từ Excel/Word), **ô công việc** bấm tick trực tiếp, **khối mã tô màu 8 ngôn ngữ** có header badge, nút `Ngắt dòng` & `Sao chép` (`Đã chép ✓`).
  - Hệ công thức LaTeX (`Cambria Math`, phân số, căn, tích phân, ma trận, `cases`, `aligned`…) render offline và chuyển đổi tức thì giữa `MathType` và `LaTeX`.
  - Dán ảnh trực tiếp bằng `Ctrl+V` vào thư mục `assets/`; cây thư mục đa cấp, tìm xuyên thư mục, kéo thả/ghim tab, đổi tên tệp và khôi phục phiên làm việc.
- **Xuất tài liệu chuyên nghiệp:**
  - **Word (`.docx`)** với hộp thoại tùy chọn (2 preset, A4/Letter, dọc/ngang, font, lề, đánh số mục, mục lục tự động, Header/Footer + `Trang X / Y`), phương trình chuyển sang **Word Equation (OMML)** chỉnh sửa được.
  - **PDF sạch (`.pdf`)** trực tiếp qua **Chrome / Edge headless** (`--no-pdf-header-footer`, không dính đường dẫn `file:///`). Hỗ trợ ổn định cả khi mở ứng dụng trực tiếp từ Windows Explorer.
  - **HTML độc lập (`.html`)** nhúng sẵn ảnh & MathML, kèm **Mục lục nổi**, 3 theme, nút `MathType ⇄ LaTeX` và nút `Sao chép` mã.
  - **Xuất hàng loạt (`Lô…`)** nhiều tab hoặc cả thư mục ra `.docx` / `.html` / `.pdf`, kèm nút mở thẳng thư mục kết quả trong Explorer.
- **Sửa lỗi trình bày & font tiếng Việt cũ (`Ctrl+Shift+F`):** Khôi phục chữ UTF-8 vỡ mã, chuyển **TCVN3 (`.VnTime`)** và **VNI** sang Unicode chuẩn, đổi ký tự **Symbol/MathType** (`U+F0xx`) về ký hiệu toán chuẩn, chuẩn hóa dấu công thức `$...$` / `$$...$$`, bảng và danh sách dán từ Word/PDF.
- **Điều hướng thông minh:** Thanh bên 2 tab (**Mục lục** có ô lọc & nhánh thu/mở, **Thư mục**), cuộn đồng bộ 2 chiều, **Soft Wrap**, cụm **Zoom (`−` / `120%` / `+` + `Ctrl+Cuộn chuột`)**, **Bảng lệnh nhanh (`Ctrl+Shift+P`)** hỗ trợ gõ tiếng Việt không dấu và **Trang bắt đầu** với 3 thẻ thao tác nhanh.

## Ảnh chụp giao diện (`v1.1.0`)

| Giao diện Sáng — Xem trước trang giấy | Giao diện Tối Obsidian — Mã nguồn & Công thức |
|---|---|
| ![Xem trước Sáng v1.1.0](docs/v1.1.0-light.png) | ![Xem trước Tối Obsidian v1.1.0](docs/v1.1.0-dark.png) |

| Bảng lệnh nhanh (`Ctrl+Shift+P`) | Trang bắt đầu (Welcome) |
|---|---|
| ![Bảng lệnh nhanh v1.1.0](docs/v1.1.0-palette.png) | ![Trang bắt đầu v1.1.0](docs/v1.1.0-welcome.png) |

## Cài đặt & Sử dụng nhanh

### Cách 1: Dùng bản dựng sẵn (khuyên dùng)
1. Tải gói phát hành `MarkdownTabs-Rust_v1.1.0.zip`.
2. Giải nén và nhấp đúp **`Cai-dat-MarkdownTabs.bat`** (không cần quyền Administrator, không cần cài Python hay Rust) để cài đặt vào `%LOCALAPPDATA%\Programs\Markdown Tabs` và gắn liên kết mở mặc định file `.md`.
3. Mở tệp mẫu [`mau-thu/Test-Xuat-file_v0.6.md`](mau-thu/Test-Xuat-file_v0.6.md) để kiểm thử hiển thị hình ảnh, bảng, công thức và xuất `.docx` / `.html` / `.pdf`.

### Cách 2: Tự biên dịch từ mã nguồn
Yêu cầu: **Rust** (toolchain `stable-msvc`) và **Visual Studio Build Tools** trên Windows.

```powershell
$env:CARGO_TARGET_DIR = "D:\dev\Markdown Tabs\target"
cd src-rust
cargo test --release
cargo build --release
```

Tệp thực thi sau khi biên dịch nằm tại `D:\dev\Markdown Tabs\target\release\MarkdownTabs.exe`. Nếu chỉnh sửa bộ biểu tượng trong `tools\gen_icons.py`, chạy lại:

```powershell
python tools/gen_icons.py
```

## Bảng phím tắt

| Phím tắt | Chức năng |
|---|---|
| `Ctrl+N` / `Ctrl+O` | Tạo tài liệu mới / Mở file (chọn được nhiều file) |
| `Ctrl+S` / `Ctrl+Shift+S` | Lưu / Lưu thành… |
| `Ctrl+W` / `Ctrl+Shift+T` | Đóng tab hiện tại / Mở lại tab vừa đóng |
| `Ctrl+1` / `Ctrl+2` / `Ctrl+3` | Chuyển chế độ: Soạn thảo / Xem trước / Chia đôi |
| `Ctrl+Shift+P` / `Ctrl+P` | Bảng lệnh nhanh (không dấu) / In hoặc Lưu PDF |
| `Ctrl+F` / `Ctrl+H` | Tìm kiếm / Thay thế (`Enter`: kết quả tiếp, `Esc`: đóng) |
| `Ctrl+Shift+F` | Mở hộp thoại Sửa lỗi trình bày, font chữ & công thức |
| `Alt+M` | Chuyển đổi hiển thị công thức `MathType ⇄ LaTeX` |
| `Ctrl+B` / `Ctrl+I` / `Ctrl+K` | Định dạng **Đậm** / *Nghiêng* / Chèn liên kết |
| `Ctrl++` / `Ctrl+-` / `Ctrl+0` | Phóng to / Thu nhỏ / Đặt lại 100% (hỗ trợ `Ctrl + Cuộn chuột`) |
| `F11` / `F1` | Toàn màn hình / Bảng phím tắt |

## Cấu trúc kho mã nguồn

```text
01_REPO_GITHUB/
├── src-rust/              # Mã nguồn Rust (main.rs, features.rs, ui_tokens.rs, export.rs, math.rs, docx.rs, fixer.rs, syntax.rs, workspace.rs...)
├── tools/gen_icons.py     # Công cụ sinh bộ biểu tượng SVG vector -> src-rust/src/icons_data.rs
├── docs/                  # Ghi chú phát hành (GHI-CHU-v1.1.0.md), bản demo & ảnh chụp v1.1.0
├── mau-thu/               # Các tệp Markdown mẫu kiểm thử công thức, bảng, ảnh & font cũ
├── BAN-GIAO.md            # Hiện trạng phát triển & ghi chú môi trường build
└── LICHSU-REV.md          # Lịch sử các phiên bản từ v0.1 đến v1.1.0
```
