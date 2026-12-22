# Lịch sử các bản Markdown Tabs

| Bản | Nội dung chính | Vị trí lưu |
|---|---|---|
| v1.0.0 | Hộp thoại tùy chọn xuất Word (2 preset, A4/Letter, dọc/ngang, font, lề, đánh số mục, TOC tự động, Header/Footer + `Trang X / Y`); xuất PDF sạch trực tiếp qua Edge/Chrome headless (`--no-pdf-header-footer`); HTML độc lập nâng cao (Mục lục nổi, 3 theme, nút `MathType ⇄ LaTeX`, nút `Sao chép` mã); xuất hàng loạt (`Lô…`) DOCX/HTML/PDF; dọn cảnh báo Rust (`58 → 3`) | Kho này |
| v0.9.0 | Tách `syntax.rs` & `workspace.rs`; dán ảnh `Ctrl+V` vào `assets/`, dán bảng Excel/Word → Markdown; bảng ký hiệu `Ω` (Hy Lạp, Toán tử, Đơn vị kỹ thuật); menu chỉnh bảng; soạn thảo thông minh (tô dòng, tiếp nối danh sách, `Tab`/`Shift+Tab`, xem thử công thức nổi); Callout 5 loại đồng bộ Xem trước/HTML/DOCX; tô màu cú pháp 8 nhóm ngôn ngữ; tick ô công việc & Lightbox ảnh; cây thư mục đa cấp + tìm xuyên thư mục; kéo thả, ghim tab, đổi tên tệp | Kho này |
| v0.8.0 | Lưu lịch sử tab (30 tệp), khôi phục phiên ghép file Explorer, lưu riêng `view type` + chế độ công thức cho từng tệp; công thức serif `Cambria Math` + nút chuyển `MathType ⇄ LaTeX`; GUI 2 tầng mới (nhãn Xuất, Sepia, chọn Font & Độ rộng trang, Undo/Redo 100 bước); Mục lục tự sáng + thu/mở nhánh; Bảng lệnh nhanh mới (`@`, `:`, không dấu); sửa lỗi `Ctrl+Shift+P`/`Ctrl+P`, `$` tiền tệ HTML/PDF, ngắt dòng khối mã; chuyển build sang `D:\dev\Markdown Tabs\` | Kho này |
| v0.7.10 | Bỏ thanh cuộn ngang bảng và lỗi lưu vết cột của `Grid`; tổng độ rộng các cột luôn khớp 100% bề rộng khung xem và tự co giãn (auto-resize) khi thay đổi kích thước cửa sổ | Kho này |
| v0.7.9 | Bỏ giới hạn cố định khổ giấy `840 px` để text flow chạy tự do theo cửa sổ hiển thị; phân bổ độ rộng cột bảng theo nội dung thực tế | Kho này |
| v0.7.8 | Bổ sung điều hướng bàn phím `Home`, `End`, `Page Up`, `Page Down`, `Shift+Page Up` (lên đầu file) và `Shift+Page Down` (xuống tận cùng) cho cả Xem trước, Soạn thảo, Chia đôi và Trang bắt đầu; cập nhật bảng phím tắt `F1` và thêm 4 unit test kiểm chứng | Kho này |
| v0.7.7 | Sửa gốc lỗi tràn lề phải do `$` tiền tệ bị nhận nhầm thành InlineMath khổng lồ: thoát `$` tiền tệ an toàn trên bản sao trước khi parse AST (giữ nguyên `doc.text` & `**bold**`), cô lập `max_rect` từng block trong `render_blocks`, bọc cuộn ngang cục bộ cho `Block::Table` và công thức quá rộng trong `show_math`, kiểm `long_tok` trên toàn đoạn ghép và thêm unit test tái hiện | Kho này |
| v0.7.6 | Rà soát toàn diện pipeline render Xem trước & Trang bắt đầu: bỏ hoàn toàn `ui.horizontal_top` bọc trang giấy (chuyển sang `outer_margin` thuần dọc), đo `viewport_w` ngoài `ScrollArea`, khóa `set_width/set_max_width` + `Wrap` trên trang giấy, danh sách, trích dẫn và khối mã, khôi phục `job.wrap.max_width = INFINITY` an toàn cho ô bảng hẹp | Kho này |
| v0.7.5 | Sửa triệt để lỗi lệch trang giấy Xem trước sang phải: đo bề rộng khung nhìn bên ngoài `ScrollArea::vertical()`, bỏ `item_spacing.x` thừa trước trang giấy và khóa `job.wrap.max_width` theo `available_width` | Kho này |
| v0.7.4 | Sửa dứt điểm lỗi tràn lề phải trang Xem trước khi file chứa chuỗi dài không khoảng trắng (dính chữ, đường dẫn, SHA-256, URL): khóa cứng `set_max_width` trên trang giấy, danh sách, trích dẫn và tự bật `break_anywhere` có điều kiện cho chuỗi > 40 ký tự | Kho này |
| v0.7.3 | Bổ sung nút & cơ chế Cuộn đồng bộ 2 chiều (Soạn thảo ↔ Xem trước), sửa hoàn chỉnh Zoom In/Out (nút − / 100% / + ở thanh trạng thái, Ctrl+Cuộn chuột và Ctrl++ / Ctrl+- / Ctrl+0) | Kho này |
| v0.7.2 | Bản bàn giao hoàn thiện sau rà soát toàn diện: tách vùng bấm tab không cấn nút ×, căn mũi tên menu không đè icon, thanh Tìm/Thay thế trên đỉnh có đếm x/y & nút Trước/Tiếp, tab Thư mục duyệt file .md thật, tắt cuộn ngang khi Soft Wrap, phân tách tiêu đề bảng, trang bắt đầu dạng trang giấy, thêm Ctrl+P, giảm cảnh báo biên dịch | Kho này |
| v0.7.1 | Sửa lỗi xếp ngang khung Xem trước, gộp thanh đỉnh thành đúng 2 tầng như bản demo (Tab tài liệu chung hàng tiêu đề, bỏ 7 tab Ribbon thừa, icon đơn sắc tinh gọn, 5 nút Xuất Word/PDF/MD/HTML/In cạnh Gần đây, thanh bên 2 tab Mục lục/Thư mục) | Kho này |
| v0.7.0 | Nâng cấp toàn diện UI/UX: trang giấy xem trước trên nền 4 tầng, cụm 5 nút Xuất Word/PDF/MD/HTML/In cạnh Tệp gần đây, Soft Wrap, thanh trạng thái 3 vùng hiện Đã lưu/Chưa lưu, Bảng lệnh nhanh (Ctrl+Shift+P), Zen mode, lọc Mục lục, Copy khối mã, menu chuột phải & đóng tab chuột giữa, kéo chỉnh kích thước 3 vùng | Kho này |
| v0.6.0 | Giao diện mới (Ribbon biểu tượng nhỏ + tooltip, Sáng/Tối trên thanh trên cùng, 4 màu chủ đạo); xuất file: ảnh (đường dẫn lạ, WebP/BMP, data URI, ảnh mạng, thẻ HTML), bảng (căn lề, độ rộng cột, `<br>`), công thức Word (ma trận, `cases`, `aligned`); HTML/PDF nhúng ảnh | `..\03_ONEDRIVE_BACKUP\releases\MarkdownTabs-Rust_v0.6.0.zip` |
| v0.5.0 | Ribbon 7 tab, mặc định Xem trước, sửa lỗi trình bày/font/công thức (TCVN3, VNI, Symbol), xuất DOCX đúng chuẩn, Gần đây, thống kê, tự lưu | `..\03_ONEDRIVE_BACKUP\releases\MarkdownTabs-Rust_v0.5.0.zip` (mã nguồn có trong lịch sử git) |
| v0.4.1 | Sửa lỗi giao diện (`SUA-LOI-GIAO-DIEN_v0.4.1.md`) | `..\03_ONEDRIVE_BACKUP\legacy_versions\MarkdownTabs_Rust_v0.4.1_src` |
| v0.4 | Menu, thu phóng | `legacy_versions\MarkdownTabs_Rust_v0.4` |
| v0.3 | Giao diện sáng/tối, menu | `legacy_versions\MarkdownTabs-Rust_v0.3` |
| v0.2, v0.1 | Bản Rust đầu tiên | `releases\*.zip` |
| v1.1, v1.2 (Python) | Bản Python/Tk gốc | `legacy_versions\python_v1.x` |

Zip phát hành: `..\03_ONEDRIVE_BACKUP\releases\`. Bản trùng (tệp có "(1)") để ở `releases\_trung-lap`.

## v0.6 (đang thiết kế)
Giao diện mới: thanh tiêu đề có ô tìm lệnh và chuyển chế độ xem, Ribbon ô biểu tượng màu theo nhóm, tab tài liệu có dấu chưa lưu, mục lục bên trái sáng theo vị trí đọc, giấy xem trước bo góc, sáng/tối cùng chất lượng, màu chủ đạo đổi được. Mới có demo, chưa có mã.
