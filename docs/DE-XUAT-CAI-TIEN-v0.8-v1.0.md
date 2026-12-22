# Đề xuất cải tiến toàn diện Markdown Tabs (v0.8.0 → v1.0.0)

Ngày lập: 2026-12-22
Cơ sở đối chiếu: mã nguồn **v0.7.10** (`src-rust/src/`), tài liệu bàn giao (`BAN-GIAO.md`, `LICHSU-REV.md`), ảnh chụp giao diện thực tế (`docs/0.7.3-1.png` → `docs/0.7.3-3.png`) và các quyết định đã thống nhất cùng người dùng.
Bản demo tương tác đi kèm: [demo-v0.8.0.html](demo-v0.8.0.html) (mở trực tiếp bằng trình duyệt, chạy hoàn toàn ngoại tuyến).

---

## 1. Định vị sản phẩm & phạm vi đã chốt

- **Định vị:** Ứng dụng **đa năng cân bằng** — lấy việc đọc, soạn thảo và xuất **báo cáo kỹ thuật** (Word, PDF, HTML chuẩn, công thức toán, bảng biểu, hình ảnh) làm trụ cột, đồng thời bổ sung tiện ích quản lý tài liệu/ghi chú hiện đại (cây thư mục, tìm xuyên tệp, tab nâng cao, bảng lệnh nhanh).
- **Phong cách giao diện:** Thanh đỉnh **2 tầng tinh gọn hiện đại** — giữ 1 thanh công cụ ngang nhưng thêm **nhãn ngắn cho cụm Xuất** (`Word`, `PDF`, `MD`, `HTML`, `In`), màu nhấn phân biệt nhẹ theo nhóm lệnh, nút Hoàn tác / Làm lại, nút bảng ký hiệu `Ω`, nút chuyển chế độ hiển thị công thức **`MathType ⇄ LaTeX`**, và đo độ rộng động chống cắt/lệch nút ở mọi tỷ lệ màn hình (DPI).
- **Lộ trình triển khai:** 3 chặng phát hành rõ ràng: **v0.8.0 → v0.9.0 → v1.0.0**.
- **Hạng mục tạm hoãn (không đưa vào đợt này):** Sơ đồ Mermaid, hiển thị thẻ YAML Frontmatter, và chọn tệp mẫu Word riêng (`.docx` template).

---

## 2. Kết quả rà soát mã nguồn v0.7.10 — Lỗi & điểm nghẽn đã xác minh

| Mã | Mức độ | Hiện trạng thực tế (đối chiếu mã nguồn v0.7.10) | Vị trí gốc | Hướng xử lý |
|---|---|---|---|---|
| **B1** | Nghiêm trọng | Bấm `Ctrl+Shift+P` mở **Bảng lệnh nhanh** đồng thời kích hoạt nhầm lệnh **In / Xuất PDF** (mở trình duyệt), do `features.rs` bắt `Ctrl+P` mà không loại trừ phím `Shift`. | `src-rust/src/features.rs:495`, `src-rust/src/main.rs:3031` | Gộp xử lý phím tắt về một nơi duy nhất; tách rõ `Ctrl+P` (`!shift`) và `Ctrl+Shift+P`. |
| **B2** | Cao | **Xuất HTML / PDF** gọi thẳng bộ phân tích Markdown mà không chạy bước bảo vệ dấu `$` tiền tệ (`escape_currency_for_parse`), khiến tài liệu có giá tiền (vd. `$0,777`, `$8,5/tháng`) hiển thị sai dù khung Xem trước đã sửa từ v0.7.7. | `src-rust/src/features.rs:1777` | Dùng chung hàm chuẩn hóa tiền tệ trước khi xuất HTML/PDF; thêm kiểm thử đơn vị tái hiện. |
| **B3** | Cao | **Khối mã (code block)** luôn ép bẻ chữ giữa từ (`break_anywhere = true`), gây vỡ chữ khó đọc (vd. `clau / de-code`, `code / x`) như thấy trên `0.7.3-2.png`; chưa có tô màu cú pháp. | `src-rust/src/main.rs:1312` | Mặc định ngắt theo ranh giới từ (hoặc cho bật/tắt cuộn ngang); bổ sung bộ tô màu cú pháp nhẹ theo ngôn ngữ. |
| **B4** | Cao | **Công thức xuống dòng `\\`** nằm ngoài `\begin{aligned}` / `\begin{cases}` bị bỏ trống (không xuống dòng); một số công thức lồng phức tạp bị lệch đường cơ sở (`baseline`) do ước lượng cố định với font `DejaVuSans` thay vì font toán serif chuyên dụng; chưa có nút chuyển xem **`MathType ⇄ LaTeX`**. | `src-rust/src/math.rs:795`, `836`, `src-rust/src/main.rs:793`, `944` | Sửa `Node::Newline` trong bố cục dòng; nhúng/ưu tiên font toán học serif (`Cambria Math` trên Windows hoặc `STIX Two Math` dự phòng); tinh chỉnh vị trí trên/dưới của `sup`/`sub`, `frac`, `sqrt`, `sum`/`int`; sửa cờ `disp && false` ở `main.rs:944`; thêm nút chuyển `MathType ⇄ LaTeX`. |
| **B5** | Trung bình | **Độ rộng cụm nút phải trên thanh tiêu đề** đang dự trữ cứng (`320 px` / `515 px`) thay vì đo bề rộng thực, dễ gây khoảng trống thừa hoặc cắt nút khi đổi DPI 125%/150%. | `src-rust/src/features.rs:937-939` | Đo/lưu kích thước thực của cụm nút phải ở khung trước để chừa đúng chỗ cho dải tab ở giữa. |
| **B6** | Trung bình | **Bảng lệnh nhanh** mới có 18 lệnh tĩnh, chưa tự đặt con trỏ vào ô nhập, chưa hỗ trợ phím mũi tên `↑`/`↓`/`Enter`, chưa nhảy được tới tệp, tiêu đề (`@`) hay số dòng (`:`). | `src-rust/src/features.rs:1680-1765` | Thiết kế lại đầy đủ điều hướng bàn phím, tìm không dấu tiếng Việt, nhóm lệnh và chế độ `@` / `:`. |
| **B7** | Trung bình | **Lưu phiên làm việc (`session.json`)** mới lưu danh sách tệp, giao diện sáng/tối, zoom, màu chủ đạo, wrap, cuộn đồng bộ; chưa lưu tab đang chọn, chế độ xem, trạng thái/độ rộng thanh bên, tỷ lệ chia đôi, kích thước/vị trí cửa sổ, tab đã ghim, chế độ giấy ấm (Sepia), font đọc, độ rộng trang và chế độ MathType/LaTeX. | `src-rust/src/main.rs:1601-1617` | Mở rộng cấu trúc phiên với các giá trị mặc định tương thích ngược hoàn toàn bản cũ. |
| **B8** | Trung bình | **Hoàn tác (Undo) tách rời**: các nút định dạng và sửa lỗi ghi thẳng vào `doc.text` bên ngoài bộ nhớ hoàn tác của ô soạn thảo; bộ sửa lỗi chỉ giữ 1 bước hoàn tác (`fx_undo`). | `src-rust/src/main.rs:2037-2050`, `src-rust/src/features.rs:528-583`, `846` | Xây dựng lịch sử Hoàn tác / Làm lại (stack nhiều bước) thống nhất theo từng tab. |
| **B9** | Thấp | Thao tác chuột phải **Đóng các tab khác** tự động bỏ qua tab chưa lưu mà không báo người dùng; một số mã cũ không còn dùng (`SYMBOLS`, `RibbonTab`, `change_case`, `hue_color`). | `src-rust/src/features.rs:9`, `437`, `659`, `1042`; `src-rust/src/main.rs:2155` | Đưa `SYMBOLS` thành **Bảng ký hiệu `Ω`** thực tế; cảnh báo/báo số tab giữ lại khi đóng các tab khác; dọn mã thừa khi tách module. |
| **B10** | Kiến trúc | `src-rust/src/main.rs` hiện dài **4.313 dòng** gộp cả parser, theme, layout bảng, trình xem, trình soạn thảo và vòng lặp ứng dụng — khó bảo trì và dễ phát sinh lỗi dây chuyền khi mở rộng. | `src-rust/src/main.rs` | Tách dần theo chức năng (`theme.rs`, `parser.rs`, `preview.rs`, `editor.rs`, `tabs.rs`, `export_html.rs`, `cmd_palette.rs`, `session.rs`). |

> [!NOTE]
> Các số liệu hiệu năng hoặc mức tiêu thụ bộ nhớ sau nâng cấp **chưa có dữ liệu thực nghiệm / cần đo đạc thực tế trên Windows** ở từng chặng phát hành.

---

## 3. Thiết kế cải tiến chi tiết

### 3.1. Bố cục giao diện 2 tầng hiện đại (GUI)

1. **Hàng 1 — Thanh tiêu đề & Tab hợp nhất (~40 px):**
   - Trái: Nút logo `[M]` (ẩn/hiện thanh bên trái), dải tab có cuộn ngang mượt.
   - Tab tài liệu nâng cao: chấm cam báo *Chưa lưu*, biểu tượng **ghim tab** (tab ghim thu gọn nằm đầu dải), **kéo thả đổi thứ tự**, bấm giữa đóng tab, menu chuột phải đầy đủ (*Đóng tab*, *Đóng các tab khác*, *Đóng các tab bên phải*, *Ghim / Bỏ ghim*, *Đổi tên tệp*, *Mở thư mục chứa tệp*, *Sao chép đường dẫn*).
   - Giữa/Phải: nút `+` (Tab mới), nút danh sách tab tràn khi mở quá nhiều tệp.
   - Phải (tự đo độ rộng động): nút **Bảng lệnh nhanh** (`Ctrl+Shift+P`), bộ chuyển **Soạn thảo / Xem trước / Chia đôi**, nút **Tùy biến hiển thị** (Sáng / Tối / Giấy ấm Sepia, 4 màu chủ đạo, font đọc, độ rộng trang Gọn/Vừa/Rộng), nút **Toàn màn hình tập trung (Zen)**.
2. **Hàng 2 — Thanh công cụ 1 dòng có nhãn xuất & nhấn màu nhẹ theo nhóm (~40 px):**
   - **Nhóm Tệp:** Menu Tệp ▾, Lưu, Gần đây ▾.
   - **Nhóm Xuất (có nhãn ngắn rõ nghĩa):** **`Word`**, **`PDF`**, **`MD`**, **`HTML`**, **`In`**, kèm nút **Xuất hàng loạt…**.
   - **Nhóm Lịch sử:** Hoàn tác (`Ctrl+Z`), Làm lại (`Ctrl+Y`).
   - **Nhóm Định dạng:** Đậm, Nghiêng, Gạch ngang, Mã trong dòng, Tiêu đề (`H1–H6` ▾), Danh sách chấm, Danh sách số, Ô công việc, Trích dẫn / Callout ▾.
   - **Nhóm Toán & Chèn:** Bảng (kèm menu thêm/xóa hàng cột), **`$x$`**, **`$$`**, **Mẫu công thức `Σ` ▾** (có xem trước trực quan theo nhóm), **Ký hiệu `Ω` ▾** (Hy Lạp, Toán tử, Đơn vị kỹ thuật ăn mòn: `°C`, `mm/yr`, `mV`, `MPa`, `µm`, `Ω`, `‰`…), nút chuyển **`MathType ⇄ LaTeX`**, Ảnh, Liên kết.
   - **Nhóm Công cụ:** Tìm / Thay thế, Sửa lỗi trình bày & font, Khác ▾ (Kiểm tra công thức, Căn chỉnh bảng, Thống kê, Tự động lưu, Phím tắt, Cú pháp).
   - **Quy tắc màu nhóm:** Dùng 1 sắc độ rất nhẹ (viền/icon tinh tế) tách biệt 5 nhóm thay vì sặc sỡ; đảm bảo tương phản tốt ở cả Sáng, Tối và Giấy ấm (Sepia).
3. **Thanh bên trái (2 tab nâng cấp, kéo chỉnh độ rộng):**
   - **Tab Mục lục:** Ô lọc nhanh, **tự động tô sáng mục đang đọc** khi cuộn Xem trước hoặc di chuyển con trỏ Soạn thảo, nút **thu gọn / mở rộng từng nhánh H1–H6** (và nút thu/mở tất cả).
   - **Tab Thư mục:** Khu vực **Đang mở** + **Cây thư mục đa cấp** (mở rộng thư mục con, tạo tệp mới, đổi tên, mở thư mục trong File Explorer) + **ô tìm chữ xuyên toàn bộ thư mục** hiển thị tên tệp, số dòng và đoạn trích để bấm nhảy thẳng tới vị trí.
4. **Thanh trạng thái 3 vùng:**
   - Trái: `● Đã lưu / Chưa lưu`, tên tệp (hover xem đường dẫn đầy đủ), thông báo trạng thái ngắn.
   - Phải: `MathType / LaTeX`, `Wrap: Bật/Tắt`, `Cuộn đồng bộ`, `− 100% +`, `UTF-8 | Dòng x, Cột y | Số từ · Ký tự`.

---

### 3.2. Hiển thị công thức chuẩn MathType & nút chuyển `MathType ⇄ LaTeX`

Mục tiêu: mang lại trải nghiệm đọc và soát công thức giống **MathType / Word Equation** ngay trong khung Xem trước, đồng thời cho phép kỹ sư kiểm tra nhanh mã LaTeX gốc chỉ bằng 1 lần bấm.

1. **Nâng cấp bộ dựng công thức nội bộ (`math.rs`):**
   - **Font toán học chuyên dụng:** Ưu tiên `Cambria Math` (có sẵn trên Windows) cho biến nghiêng, số, ký tự Hy Lạp và toán tử; dự phòng `STIX Two Math` / `DejaVuSans` để nhất quán khi chuyển máy.
   - **Đa dòng chuẩn:** Sửa `Node::Newline` để hỗ trợ xuống dòng `\\` cả trong `$$...$$` thường lẫn `\begin{aligned}`, `\begin{cases}`, `\begin{pmatrix}`, `\begin{bmatrix}`, `\begin{vmatrix}`; căn lề theo `&` hoặc dấu `=`, giữ khoảng cách dòng cân đối.
   - **Căn chỉnh ký hiệu chuẩn MathType:**
     - Chỉ số trên/dưới (`sup`/`sub`) và kết hợp (`x_i^2`): hạ/nâng chính xác theo `x-height`, không đè lên phân số hoặc căn.
     - Phân số (`\frac`, `\dfrac`, `\tfrac`): căn đúng trục toán học (`math axis`), vạch ngang mảnh đều, tử/mẫu không dính vào vạch.
     - Căn thức (`\sqrt`, `\sqrt[n]`): móc căn co giãn ôm đúng chiều cao biểu thức lồng nhau (phân số trong căn, căn lồng căn); chỉ số bậc `n` đặt gọn trên vai móc.
     - Toán tử lớn (`\sum`, `\prod`, `\int`, `\iint`, `\oint`, `\lim`): chế độ hiển thị riêng dòng (`$$...$$`) tự đặt cận trên/dưới thẳng hàng (hoặc cận phải đẹp với tích phân); chế độ trong dòng gọn gàng không phá giãn dòng văn bản.
     - Dấu mũ/vectơ/thanh ngang (`\hat`, `\vec`, `\bar`, `\tilde`, `\dot`, `\ddot`, `\overline`, `\underline`, `\overbrace`, `\underbrace`) co theo bề rộng thân biểu thức.
   - **Cơ chế an toàn:** Sửa cờ `disp && false` (`main.rs:944`); báo rõ công thức lỗi bằng gạch chân đỏ mờ và chú thích chi tiết khi rê chuột.
2. **Nút chuyển chế độ hiển thị `MathType ⇄ LaTeX`:**
   - **Toàn tài liệu:** 1 nút gạt rõ ràng ngay trên thanh công cụ (và trong thanh trạng thái + Bảng lệnh nhanh `Ctrl+Shift+P`), lưu vào `session.json`.
   - **Từng công thức riêng lẻ:** Khi rê chuột vào bất kỳ công thức nào trong khung Xem trước, hiện nút nhỏ nổi góc phải (`LaTeX` / `MathType` + `Sao chép`) để soi nhanh mã nguồn hoặc sao chép mã LaTeX mà không phải đổi toàn tài liệu.
   - **Nhất quán khi xuất:** Xuất Word giữ nguyên **OMML Equation** (sửa trực tiếp bằng Equation/MathType trong Word); xuất HTML/PDF nhúng **MathML chuẩn** (hoặc chế độ tùy chọn hiện nguồn LaTeX nếu người dùng bật khi soát bản nháp).

---

### 3.3. Nâng cấp khung Xem trước & nội dung kỹ thuật

- **Khối mã (code block):**
  - Bỏ ép bẻ chữ giữa từ (`break_anywhere = false` mặc định); thêm nút chuyển **Ngắt dòng / Cuộn ngang** ngay trên góc khối mã cạnh nút **Sao chép**.
  - Tô màu cú pháp nhẹ, chạy nội bộ (không cần mạng): **Python, Bash/PowerShell, SQL, JSON, YAML, Rust, HTML/CSS, LaTeX**.
- **Khối cảnh báo / ghi chú (Callout/Alerts):**
  - Hỗ trợ cú pháp chuẩn `> [!NOTE]`, `> [!TIP]`, `> [!IMPORTANT]`, `> [!WARNING]`, `> [!CAUTION]` (hiển thị hộp có biểu tượng, tiêu đề đậm, thanh nhấn màu dọc).
  - Đồng bộ trên cả **Xem trước**, **HTML/PDF** và **Word DOCX** (dựng thành bảng 1 ô viền trái dày + nền màu nhạt).
- **Tương tác trực tiếp trên Xem trước:**
  - **Ô công việc (`- [ ]` / `- [x]`):** bấm tick trực tiếp trên trang Xem trước sẽ cập nhật đúng dòng trong văn bản Markdown gốc và đưa vào lịch sử Hoàn tác.
  - **Phóng to ảnh (Lightbox):** bấm vào ảnh mở lớp phủ toàn cửa sổ nền mờ, hỗ trợ cuộn chuột phóng to/thu nhỏ, kéo ảnh, nút `Esc` để đóng, xem chú thích và đường dẫn ảnh.
- **Tùy biến giao diện đọc (lưu theo phiên):**
  - **3 chế độ màu:** Sáng, Tối, **Giấy ấm (Sepia)** (nền vàng ngà dịu mắt khi đọc tài liệu dài).
  - **Font đọc:** `Inter` (mặc định), `Segoe UI`, `Times New Roman` (học thuật / báo cáo chuẩn).
  - **3 mức độ rộng trang:** Gọn (`760 px`), Vừa (`960 px`), Rộng (tự do theo cửa sổ như v0.7.10).
- **Bảng biểu:** Giữ cơ chế co giãn 100% bề rộng khung xem của v0.7.10; bổ sung thao tác nhanh khi con trỏ nằm trong bảng (*Thêm hàng trên/dưới*, *Thêm cột trái/phải*, *Xóa hàng/cột*, *Căn lề trái/giữa/phải*, *Căn chỉnh đẹp Markdown*).

---

### 3.4. Soạn thảo thông minh, dán đa năng & Bảng lệnh nhanh

- **Dán ảnh từ clipboard (`Ctrl+V`):** Khi clipboard chứa ảnh chụp màn hình hoặc ảnh sao chép, tự lưu thành tệp PNG đặt tên gọn (vd. `assets/<ten-file>_YYYYMMDD_HHMMSS.png`), chèn cú pháp `![mô tả](assets/...)` tại con trỏ và hiển thị ngay trên Xem trước.
- **Dán bảng từ Excel / Word:** Khi dán dữ liệu dạng TSV/HTML table từ Excel hoặc bảng Word, tự động nhận diện và chuyển thành **bảng Markdown chuẩn** (kèm dòng phân cách `|---|`); có tùy chọn *Dán văn bản thuần* (`Ctrl+Shift+V`) khi không muốn chuyển.
- **Hỗ trợ soạn thảo thông minh (bật/tắt được):**
  - Tô sáng nền nhẹ dòng đang đặt con trỏ.
  - Tự tiếp nối danh sách (`-`, `1.`, `- [ ]`) khi nhấn `Enter`; nhấn `Enter` trên dòng rỗng sẽ thoát danh sách.
  - `Tab` / `Shift+Tab` thụt / giảm thụt lề cho dòng hoặc vùng đang chọn (cả danh sách).
  - Tự đóng cặp ngoặc/ký hiệu: `()`, `[]`, `{}`, `""`, `` `` ``, `$$`.
  - Xem thử công thức dạng nổi nhỏ khi con trỏ hoặc chuột nằm trong `$...$` / `$$...$$`.
- **Bảng ký hiệu `Ω` (tận dụng mảng `SYMBOLS` sẵn có):**
  - Chia 3 tab ngắn: **Hy Lạp** (`α β γ δ ε θ λ μ ρ σ τ φ ω Δ Σ Ω…`), **Toán tử** (`± × ÷ ≤ ≥ ≠ ≈ ≡ ∞ ∑ ∏ ∫ √ ∂ ∇ ∈ ∉ → ⇒ ⇔…`), **Đơn vị & Kỹ thuật** (`°C`, `°F`, `mm/yr`, `mpy`, `mV`, `V_CSE`, `MPa`, `bar`, `kPa`, `µm`, `Ω·cm`, `‰`, `N/mm²`, `Ø`).
- **Bảng lệnh nhanh (`Ctrl+Shift+P`):**
  - Sửa triệt để lỗi dính `Ctrl+P`.
  - Tự đặt con trỏ vào ô tìm khi mở; hỗ trợ phím `↑`/`↓` chọn dòng, `Enter` chạy, `Esc` đóng.
  - Tìm kiếm **không dấu tiếng Việt** cho mọi lệnh (xuất, chèn, định dạng, giao diện, zoom, chuyển tab, tệp gần đây).
  - Tiền tố nhanh: **`@`** nhảy tới tiêu đề trong tài liệu; **`:`** nhảy tới số dòng; **gõ tên tệp** để chuyển tab nhanh.

---

### 3.5. Xuất bản báo cáo chuyên nghiệp (DOCX / PDF / HTML / Xuất hàng loạt)

1. **Hộp thoại Tùy chọn xuất Word (`.docx`):**
   - Khổ giấy: **A4** (mặc định) / Letter; hướng giấy: **Dọc (Portrait)** / **Ngang (Landscape)** (hữu ích cho báo cáo nhiều bảng rộng).
   - Font chữ chính: `Times New Roman`, `Arial`, `Segoe UI`, `Inter`; cỡ chữ thân (`10 / 11 / 12 / 13 pt`), giãn dòng (`1.0 / 1.15 / 1.3 / 1.5`).
   - Lề trang: Chuẩn (`2.0 cm`), Hẹp (`1.27 cm`), hoặc lề đóng quyển báo cáo (`Trái 3.0 cm, Phải 2.0 cm, Trên/Dưới 2.0 cm`).
   - Cấu trúc báo cáo: **Tự động đánh số đề mục (`1.`, `1.1.`, `1.1.1.`)**, **chèn Mục lục tự động (TOC)** cập nhật được trong Word (`Update Field`).
   - **Header / Footer & Số trang:** nhập tiêu đề đầu trang, chân trang (tên dự án/mã tài liệu/ngày), đánh số dạng `Trang X / Y`.
   - Công thức xuất chuẩn **OMML Equation** sửa được trực tiếp; Callout có khung màu & viền trái; khối mã có nền xám nhạt & font mono.
   - Lưu bộ tùy chọn xuất gần nhất vào `session.json` (và 2 preset gợi ý: *Báo cáo kỹ thuật VN* / *Bản gọn đọc nhanh*).
2. **Xuất HTML & PDF sạch:**
   - Áp dụng bộ bảo vệ `$` tiền tệ trước khi phân tích (sửa lỗi B2).
   - **Xuất PDF sạch không dính đường dẫn `file:///...`:**
     - Tự dò trình duyệt Edge / Chrome có sẵn trên Windows để xuất PDF trực tiếp qua chế độ dòng lệnh `--headless --print-to-pdf --no-pdf-header-footer` (hộp thoại lưu tệp thẳng thành `.pdf`!), **có dự phòng** mở hộp thoại In trình duyệt kèm CSS `@page` sạch nếu máy không tìm thấy Edge/Chrome.
   - **HTML độc lập nâng cao:** tùy chọn giao diện **Sáng / Tối / Giấy ấm (Sepia)**, thanh **Mục lục nổi bên trái** (tự đóng/mở trên màn hình nhỏ), nút **Sao chép mã**, nút **Chuyển MathType / LaTeX**, Callout và tô màu cú pháp.
3. **Xuất hàng loạt (Batch Export):**
   - Chọn **các tab đang mở** hoặc **cả thư mục** (tùy chọn gồm thư mục con).
   - Chọn định dạng đích (`.docx`, `.html`, `.pdf` — có thể tick nhiều định dạng cùng lúc) và thư mục đầu ra.
   - Hiển thị tiến độ từng tệp, báo cáo tóm tắt số tệp thành công/lỗi, có nút **Mở thư mục kết quả**.

---

## 4. Lộ trình triển khai 3 chặng

| Chặng | Mục tiêu & Hạng mục chính | Tiêu chí kiểm thử & nghiệm thu trên Windows thật |
|---|---|---|
| **v0.8.0** *(Nền tảng, GUI & Công thức)* | Sửa B1 (`Ctrl+Shift+P`/`Ctrl+P`), B2 (`$` tiền tệ HTML/PDF), B3 (ngắt từ khối mã), B5 (đo cụm phải động), B7 (lưu phiên đầy đủ). GUI 2 tầng mới (nhãn Xuất, màu nhấn nhẹ nhóm lệnh, Sepia, chọn font & độ rộng trang, Undo/Redo nhiều bước). Nâng cấp công thức chuẩn MathType (font toán serif, `\\` đa dòng, căn chỉnh `sup/sub`/căn/tổng) + **nút chuyển `MathType ⇄ LaTeX`**. Nâng cấp Bảng lệnh nhanh (`↑/↓/Enter`, `@`, `:`). Mục lục sáng theo vị trí đọc & thu/mở nhánh. | - Mở app kiểm tra ở 100%, 125%, 150% DPI không cắt nút.<br>- Bấm `Ctrl+Shift+P` không mở trình duyệt in.<br>- So sánh công thức đa dòng, phân số lồng, căn, sigma, ma trận ở cả 2 chế độ MathType & LaTeX.<br>- Đóng/mở lại app khôi phục đúng chế độ xem, tab, độ rộng, Sepia, zoom.<br>- Chạy toàn bộ kiểm thử tự động `cargo test --release` + test mới cho B1/B2/B3/B4/B7. |
| **v0.9.0** *(Soạn thảo thông minh & Đa tệp)* | Tách dần `main.rs` thành các module rõ ràng. Dán ảnh `Ctrl+V` vào `assets/`. Dán bảng Excel/Word → Markdown + menu thêm/xóa hàng cột. Bảng ký hiệu `Ω` (Hy Lạp, Toán tử, Đơn vị kỹ thuật). Soạn thảo thông minh (tô dòng hiện tại, tự tiếp nối danh sách, Tab/Shift+Tab, tự đóng cặp, xem thử công thức). Callout (`NOTE/TIP/IMPORTANT/WARNING/CAUTION`), tô màu cú pháp khối mã + nút cuộn ngang, tick ô công việc trên Xem trước, Lightbox phóng to ảnh. Cây thư mục đa cấp + tìm xuyên tệp. Quản lý tab (kéo thả, ghim, đóng bên phải, đổi tên, mở thư mục). | - Dán ảnh chụp màn hình (`Win+Shift+S` → `Ctrl+V`) tự lưu và hiện ngay.<br>- Copy vùng bảng từ Excel dán vào tạo bảng Markdown đúng cột.<br>- Kéo đổi thứ tự, ghim tab, khởi động lại app giữ nguyên.<br>- Tìm một từ khóa xuyên thư mục 20+ file `.md`, bấm nhảy đúng dòng.<br>- Mở tài liệu có đủ 5 loại Callout + khối mã Python/SQL/PowerShell dài. |
| **v1.0.0** *(Xuất bản báo cáo chuyên nghiệp)* | Hộp thoại **Tùy chọn xuất Word (`.docx`)** đầy đủ (A4/Letter, dọc/ngang, font, lề, đánh số đề mục, Mục lục tự động, Header/Footer số trang, Callout & code block đẹp). Xuất **PDF sạch** trực tiếp qua Edge/Chrome headless (có dự phòng mở trình duyệt). **HTML độc lập** có Mục lục nổi, 3 theme, nút `MathType ⇄ LaTeX`. **Xuất hàng loạt** nhiều tab / cả thư mục. | - Bắt buộc kiểm thử bằng `mau-thu/Test-Xuat-file_v0.6.md` + tệp mẫu báo cáo mới có Callout & công thức đa dòng.<br>- Mở DOCX trong **Word thật (COM)**: kiểm tra ảnh, bảng, đánh số mục, cập nhật Mục lục, Header/Footer số trang, sửa thử Equation OMML.<br>- Mở PDF và HTML trong **Edge thật**: không dính `file:///`, không vỡ `$` tiền tệ, công thức và ảnh nhúng đủ.<br>- Chạy xuất hàng loạt cả thư mục `mau-thu/` thành công 100%. |

---

## 5. Danh mục đối chiếu khi bắt đầu code

- Trước khi sửa mã Rust ở v0.8.0: sao lưu bản `v0.7.10` sang `..\03_ONEDRIVE_BACKUP\legacy_versions\` theo đúng quy tắc trong `CLAUDE.md`.
- Build release với `CARGO_TARGET_DIR=D:\mdtabs-target`.
- Mọi thay đổi số phiên bản cập nhật đồng bộ ở `src-rust/Cargo.toml` và hằng `VERSION` trong `src-rust/src/main.rs`.
- Mọi lỗi đã sửa (B1–B4, B7, B8) đều bổ sung unit test tái hiện trong `cargo test --release`.
