# Markdown Tabs v0.7.7 — Sửa triệt để nhận nhầm `$` tiền tệ & cô lập bề rộng từng khối

- **Không còn nhận nhầm `$` tiền tệ thành công thức toán (`parse_markdown`):** thêm bộ lọc `escape_currency_for_parse` trên bản sao trước khi phân tích AST (bảo toàn 100% `doc.text`, giữ nguyên `**bold**` như `**$0,5361/h**`, giữ nguyên công thức thật `$x^2$`, `$1+2=3$`, `$$...$$` và khối mã).
- **Cô lập bề rộng từng khối (`render_blocks` & `render_spans`):** bọc từng khối trong `allocate_ui_with_layout(vec2(block_w, 0.0))` và khóa `max_width` trong `horizontal_wrapped` để một phần tử quá khổ không bao giờ làm phình `max_rect` của các đoạn văn khác.
- **Cuộn ngang cục bộ cho bảng & công thức dài:** bọc `Block::Table` và `show_math` (khi `mb.w > avail_w`) trong `ScrollArea::horizontal()` cục bộ giới hạn theo `block_w`.
- **Kiểm `long_tok` trên chuỗi ghép toàn đoạn** trong `spans_to_job` và bổ sung unit test `currency_dollars_not_parsed_as_inline_math`.
