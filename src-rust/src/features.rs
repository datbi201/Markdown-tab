//! Giao dien ribbon (File / Dinh dang / Chen / Xem / Xuat / Cong cu / Tro giup),
//! tep gan day, hop thoai sua loi, kiem tra cong thuc, thong ke, tro giup...

use super::*;
use crate::{docx, fixer, icons, math};

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RibbonTab {
    File,
    Format,
    Insert,
    View,
    Export,
    Tools,
    Help,
}

#[allow(dead_code)]
impl RibbonTab {
    pub const ALL: [(RibbonTab, &'static str); 7] = [
        (RibbonTab::File, "File"),
        (RibbonTab::Format, "Định dạng"),
        (RibbonTab::Insert, "Chèn"),
        (RibbonTab::View, "Xem"),
        (RibbonTab::Export, "Xuất"),
        (RibbonTab::Tools, "Công cụ"),
        (RibbonTab::Help, "Trợ giúp"),
    ];
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Dialog {
    Fixer,
    Formulas,
    Stats,
    Shortcuts,
    Syntax,
    About,
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
enum CaseMode {
    Upper,
    Lower,
    Title,
}

const MAX_RECENT: usize = 15;

fn short_name(p: &str, max: usize) -> String {
    let name = Path::new(p).file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_else(|| p.to_string());
    if name.chars().count() > max {
        format!("{}…", name.chars().take(max - 1).collect::<String>())
    } else {
        name
    }
}

// ---------------------------------------------------------------- nut bieu tuong
/// Nut bieu tuong 32x30 voi hieu ung hover muot (kieu Fragma-UI).
/// `icon` bat dau bang "text:" thi ve chu thay vi hinh (vi du "text:Aa", "text:$x$").
pub fn ibtn_w(ui: &mut egui::Ui, icon: &str, tip: &str, hue: f32, enabled: bool, selected: bool, width: f32) -> egui::Response {
    let dark = ui.visuals().dark_mode;
    let sepia = is_sepia();
    let pal = ui_tokens::palette(dark, sepia);
    let sense = if enabled { egui::Sense::click() } else { egui::Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 30.0), sense);
    if ui.is_rect_visible(rect) {
        let ac = accent(dark);
        let ht = ui_tokens::smooth_hover(
            ui.ctx(),
            ui.make_persistent_id(("ibtn-hov", icon, tip)),
            resp.hovered() && enabled,
        );
        let bg = if selected {
            ac.gamma_multiply(if dark { 0.22 } else { 0.12 })
        } else if ht > 0.01 {
            mix(Color32::TRANSPARENT, ac, ht * (if dark { 0.16 } else { 0.09 }))
        } else {
            Color32::TRANSPARENT
        };
        let painter = ui.painter();
        if selected {
            painter.rect_filled(rect, egui::Rounding::same(8.0), bg);
            painter.rect_stroke(rect, egui::Rounding::same(8.0), egui::Stroke::new(1.0_f32, ac.gamma_multiply(0.55)));
        } else if ht > 0.01 {
            painter.rect_filled(rect, egui::Rounding::same(8.0), bg);
            painter.rect_stroke(
                rect,
                egui::Rounding::same(8.0),
                egui::Stroke::new(1.0_f32, pal.hairline_strong.gamma_multiply(ht * 0.65)),
            );
        }
        let _ = hue;
        let base_col = if selected {
            ac
        } else if ht > 0.01 {
            mix(pal.ink_muted, ac, ht * 0.85)
        } else {
            pal.ink_muted
        };
        let col = if enabled { base_col } else { base_col.gamma_multiply(0.32) };
        if let Some(t) = icon.strip_prefix("text:") {
            painter.text(rect.center(), egui::Align2::CENTER_CENTER, t, FontId::new(12.5, egui::FontFamily::Name("InterSemiBold".into())), col);
        } else {
            icons::paint(painter, egui::Rect::from_center_size(rect.center(), egui::vec2(17.5, 17.5)), icon, col);
        }
    }
    let resp = if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp };
    resp.on_hover_text(tip)
}

pub fn ibtn(ui: &mut egui::Ui, icon: &str, tip: &str, hue: f32, enabled: bool, selected: bool) -> egui::Response {
    ibtn_w(ui, icon, tip, hue, enabled, selected, 27.0)
}

/// Nut nhan van ban tach biet co vien nhe va hieu ung hover muot cho thanh cong cu.
fn toolbar_chip(
    ui: &mut egui::Ui,
    label: &str,
    tip: &str,
    fg: Color32,
    base_bg: Color32,
    hover_bg: Color32,
    base_stroke: Color32,
    hover_stroke: Color32,
) -> bool {
    let galley = ui.painter().layout_no_wrap(
        label.to_string(),
        FontId::new(12.0, egui::FontFamily::Name("InterSemiBold".into())),
        fg,
    );
    let w = (galley.size().x + 13.0).max(32.0);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 25.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let ht = ui_tokens::smooth_hover(ui.ctx(), ui.make_persistent_id(("tchip-hov", label, tip)), resp.hovered());
        let bg = mix(base_bg, hover_bg, ht);
        let st = mix(base_stroke, hover_stroke, ht);
        let press = if resp.is_pointer_button_down_on() { 0.8 } else { 0.0 };
        let draw_r = rect.translate(egui::vec2(0.0, press));
        let p = ui.painter();
        p.rect_filled(draw_r, egui::Rounding::same(7.0), bg);
        p.rect_stroke(draw_r, egui::Rounding::same(7.0), egui::Stroke::new(1.0_f32, st));
        p.galley(
            egui::pos2(draw_r.center().x - galley.size().x / 2.0, draw_r.center().y - galley.size().y / 2.0),
            galley,
            fg,
        );
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tip)
        .clicked()
}

fn icon_menu_impl(ui: &mut egui::Ui, icon: &str, tip: &str, hue: f32, close: egui::PopupCloseBehavior, add: impl FnOnce(&mut egui::Ui)) {
    let _ = hue;
    let id = ui.make_persistent_id(("icmenu", tip));
    let open = ui.memory(|m| m.is_popup_open(id));
    let dark = ui.visuals().dark_mode;
    let sepia = is_sepia();
    let pal = ui_tokens::palette(dark, sepia);
    let ac = accent(dark);
    let (rect, r) = ui.allocate_exact_size(egui::vec2(35.0, 29.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let ht = ui_tokens::smooth_hover(ui.ctx(), ui.make_persistent_id(("icm-hov", icon, tip)), r.hovered() || open);
        let bg = if open {
            ac.gamma_multiply(if dark { 0.22 } else { 0.12 })
        } else if ht > 0.01 {
            mix(Color32::TRANSPARENT, ac, ht * (if dark { 0.16 } else { 0.09 }))
        } else {
            Color32::TRANSPARENT
        };
        let painter = ui.painter();
        if open {
            painter.rect_filled(rect, egui::Rounding::same(8.0), bg);
            painter.rect_stroke(rect, egui::Rounding::same(8.0), egui::Stroke::new(1.0_f32, ac.gamma_multiply(0.55)));
        } else if ht > 0.01 {
            painter.rect_filled(rect, egui::Rounding::same(8.0), bg);
            painter.rect_stroke(rect, egui::Rounding::same(8.0), egui::Stroke::new(1.0_f32, pal.hairline_strong.gamma_multiply(ht * 0.65)));
        }
        let col = if open {
            ac
        } else {
            mix(pal.ink_muted, ac, ht * 0.85)
        };
        if let Some(t) = icon.strip_prefix("text:") {
            painter.text(
                egui::pos2(rect.left() + 13.0, rect.center().y),
                egui::Align2::CENTER_CENTER,
                t,
                FontId::new(15.0, egui::FontFamily::Name("InterSemiBold".into())),
                col,
            );
        } else {
            icons::paint(painter, egui::Rect::from_center_size(egui::pos2(rect.left() + 13.0, rect.center().y), egui::vec2(16.5, 16.5)), icon, col);
        }
        icons::paint(painter, egui::Rect::from_center_size(egui::pos2(rect.right() - 6.5, rect.center().y + 0.5), egui::vec2(7.5, 7.5)), "chev", pal.ink_subtle);
    }
    let r = r.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip);
    if r.clicked() {
        ui.memory_mut(|m| m.toggle_popup(id));
    }
    egui::popup_below_widget(ui, id, &r, close, |ui| {
        ui.set_min_width(188.0);
        add(ui)
    });
}

/// Nut bieu tuong mo danh sach lua chon; bam vao muc la dong lai.
pub fn icon_menu(ui: &mut egui::Ui, icon: &str, tip: &str, hue: f32, add: impl FnOnce(&mut egui::Ui)) {
    icon_menu_impl(ui, icon, tip, hue, egui::PopupCloseBehavior::CloseOnClick, add)
}

/// Nhu `icon_menu` nhung giu mo cho den khi bam ra ngoai (bang ky hieu).
#[allow(dead_code)]
pub fn icon_menu_keep(ui: &mut egui::Ui, icon: &str, tip: &str, hue: f32, add: impl FnOnce(&mut egui::Ui)) {
    icon_menu_impl(ui, icon, tip, hue, egui::PopupCloseBehavior::CloseOnClickOutside, add)
}

/// Nut trong thanh chon che do xem: nen pill truot duoc ve o lop cha (kieu Fragma-UI `SlidingTabs`).
fn seg_btn(ui: &mut egui::Ui, icon: &str, label: &str, selected: bool, tip: &str) -> (bool, egui::Rect) {
    let dark = ui.visuals().dark_mode;
    let sepia = is_sepia();
    let pal = ui_tokens::palette(dark, sepia);
    let galley = ui.painter().layout_no_wrap(
        label.to_string(),
        FontId::new(12.5, egui::FontFamily::Name("InterSemiBold".into())),
        Color32::PLACEHOLDER,
    );
    let text_w = if label.is_empty() { 0.0 } else { galley.size().x + 6.0 };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(8.0 + 14.5 + text_w + 8.0, 26.0), egui::Sense::click());
    let ht = ui_tokens::smooth_hover(ui.ctx(), ui.make_persistent_id(("seg-hov", icon, label)), resp.hovered());
    let fg = if selected {
        pal.ink
    } else {
        mix(pal.ink_muted, pal.ink, ht)
    };
    let p = ui.painter();
    if !selected && ht > 0.01 {
        p.rect_filled(rect.shrink(1.0), egui::Rounding::same(7.0), pal.ink.gamma_multiply(ht * if dark { 0.08 } else { 0.045 }));
    }
    let ic_col = if selected { accent(dark) } else { fg };
    icons::paint(p, egui::Rect::from_center_size(egui::pos2(rect.left() + 8.0 + 7.2, rect.center().y), egui::vec2(14.5, 14.5)), icon, ic_col);
    if !label.is_empty() {
        p.galley(egui::pos2(rect.left() + 8.0 + 14.5 + 5.0, rect.center().y - galley.size().y / 2.0), galley, fg);
    }
    (resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip).clicked(), rect)
}

pub fn slugify(title: &str) -> String {
    let mut out = String::new();
    for c in title.trim().chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if c.is_whitespace() || c == '-' {
            out.push('-');
        }
    }
    out
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() + 0 && i + 2 <= b.len() - 1 + 0 {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn ast_to_text(blocks: &[Block], out: &mut String, depth: usize) {
    let spans_txt = |sp: &[Span]| -> String { sp.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join("") };
    for b in blocks {
        match b {
            Block::Paragraph(sp) => {
                out.push_str(&spans_txt(sp));
                out.push_str("\n\n");
            }
            Block::Heading(_, sp, _) => {
                out.push_str(&spans_txt(sp));
                out.push_str("\n\n");
            }
            Block::Code(_, t) => {
                out.push_str(t.trim_end_matches('\n'));
                out.push_str("\n\n");
            }
            Block::List { ordered, items } => {
                for (i, it) in items.iter().enumerate() {
                    let mut inner = String::new();
                    ast_to_text(it, &mut inner, depth + 1);
                    let inner = inner.trim_end();
                    let mark = if *ordered { format!("{}. ", i + 1) } else { "- ".to_string() };
                    out.push_str(&"  ".repeat(depth));
                    out.push_str(&mark);
                    out.push_str(&inner.replace('\n', &format!("\n{}", "  ".repeat(depth + 1))));
                    out.push('\n');
                }
                out.push('\n');
            }
            Block::Quote(inner) => {
                let mut t = String::new();
                ast_to_text(inner, &mut t, depth);
                for l in t.trim_end().lines() {
                    out.push_str("| ");
                    out.push_str(l);
                    out.push('\n');
                }
                out.push('\n');
            }
            Block::Table { head, rows, .. } => {
                if !head.is_empty() {
                    out.push_str(&head.iter().map(|c| spans_txt(c)).collect::<Vec<_>>().join("\t"));
                    out.push('\n');
                }
                for r in rows {
                    out.push_str(&r.iter().map(|c| spans_txt(c)).collect::<Vec<_>>().join("\t"));
                    out.push('\n');
                }
                out.push('\n');
            }
            Block::Rule => out.push_str("----------------------------------------\n\n"),
            Block::Html(t) => {
                let txt = spans_txt(&crate::media::html_to_spans(t));
                if !txt.trim().is_empty() {
                    out.push_str(txt.trim());
                    out.push_str("\n\n");
                }
            }
        }
    }
}

fn count_blocks(blocks: &[Block], st: &mut Stats) {
    let spans = |sp: &[Span], st: &mut Stats| {
        for s in sp {
            if s.link.is_some() {
                st.links += 1;
            }
            if s.image.is_some() {
                st.images += 1;
            }
        }
    };
    for b in blocks {
        match b {
            Block::Paragraph(sp) => {
                st.paragraphs += 1;
                spans(sp, st);
            }
            Block::Heading(l, sp, _) => {
                st.headings[(*l as usize).clamp(1, 6) - 1] += 1;
                spans(sp, st);
            }
            Block::Code(..) => st.code_blocks += 1,
            Block::List { items, .. } => {
                for it in items {
                    st.list_items += 1;
                    count_blocks(it, st);
                }
            }
            Block::Quote(inner) => {
                st.quotes += 1;
                count_blocks(inner, st);
            }
            Block::Table { head, rows, .. } => {
                st.tables += 1;
                for c in head {
                    spans(c, st);
                }
                for r in rows {
                    for c in r {
                        spans(c, st);
                    }
                }
            }
            _ => {}
        }
    }
}

#[derive(Default)]
struct Stats {
    paragraphs: usize,
    headings: [usize; 6],
    code_blocks: usize,
    list_items: usize,
    quotes: usize,
    tables: usize,
    links: usize,
    images: usize,
}

pub fn align_table_lines(lines: &[String]) -> Vec<String> {
    let split = |l: &str| -> Vec<String> {
        let t = l.trim();
        let t = t.strip_prefix('|').unwrap_or(t);
        let t = t.strip_suffix('|').unwrap_or(t);
        // tach theo | nhung khong tach \|
        let mut cells = Vec::new();
        let mut cur = String::new();
        let cs: Vec<char> = t.chars().collect();
        let mut i = 0;
        while i < cs.len() {
            if cs[i] == '\\' && i + 1 < cs.len() && cs[i + 1] == '|' {
                cur.push_str("\\|");
                i += 2;
                continue;
            }
            if cs[i] == '|' {
                cells.push(cur.trim().to_string());
                cur.clear();
            } else {
                cur.push(cs[i]);
            }
            i += 1;
        }
        cells.push(cur.trim().to_string());
        cells
    };
    let is_sep = |c: &str| -> bool { !c.is_empty() && c.chars().all(|x| x == '-' || x == ':') && c.contains('-') };
    let rows: Vec<Vec<String>> = lines.iter().map(|l| split(l)).collect();
    let ncols = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    let mut aligns = vec!['l'; ncols];
    let mut sep_row: Option<usize> = None;
    for (ri, r) in rows.iter().enumerate() {
        if !r.is_empty() && r.iter().all(|c| is_sep(c)) {
            sep_row = Some(ri);
            for (ci, c) in r.iter().enumerate() {
                aligns[ci] = match (c.starts_with(':'), c.ends_with(':')) {
                    (true, true) => 'c',
                    (false, true) => 'r',
                    _ => 'l',
                };
            }
            break;
        }
    }
    let width = |s: &str| -> usize {
        s.chars()
            .map(|c| if ('\u{1100}'..='\u{115F}').contains(&c) || ('\u{2E80}'..='\u{A4CF}').contains(&c) || ('\u{AC00}'..='\u{D7A3}').contains(&c) || ('\u{FF00}'..='\u{FF60}').contains(&c) { 2 } else { 1 })
            .sum()
    };
    let mut w = vec![3usize; ncols];
    for (ri, r) in rows.iter().enumerate() {
        if Some(ri) == sep_row {
            continue;
        }
        for (ci, c) in r.iter().enumerate() {
            w[ci] = w[ci].max(width(c));
        }
    }
    rows.iter()
        .enumerate()
        .map(|(ri, r)| {
            let mut s = String::from("|");
            for ci in 0..ncols {
                let c = r.get(ci).cloned().unwrap_or_default();
                if Some(ri) == sep_row {
                    let body = match aligns[ci] {
                        'c' => format!(":{}:", "-".repeat(w[ci].saturating_sub(2))),
                        'r' => format!("{}:", "-".repeat(w[ci].saturating_sub(1))),
                        _ => "-".repeat(w[ci]),
                    };
                    s.push_str(&format!(" {body} |"));
                } else {
                    let pad = w[ci].saturating_sub(width(&c));
                    let cell = match aligns[ci] {
                        'r' => format!("{}{}", " ".repeat(pad), c),
                        'c' => format!("{}{}{}", " ".repeat(pad / 2), c, " ".repeat(pad - pad / 2)),
                        _ => format!("{}{}", c, " ".repeat(pad)),
                    };
                    s.push_str(&format!(" {cell} |"));
                }
            }
            s
        })
        .collect()
}

const MATH_TEMPLATES: &[(&str, &str)] = &[
    ("Phân số", "$\\frac{⟦a⟧}{b}$"),
    ("Căn bậc hai", "$\\sqrt{⟦x⟧}$"),
    ("Căn bậc n", "$\\sqrt[n]{⟦x⟧}$"),
    ("Luỹ thừa  xⁿ", "$x^{⟦n⟧}$"),
    ("Chỉ số dưới  xᵢ", "$x_{⟦i⟧}$"),
    ("Vectơ", "$\\vec{⟦v⟧}$"),
    ("Đạo hàm", "$\\frac{d⟦y⟧}{dx}$"),
    ("Đạo hàm riêng", "$\\frac{\\partial ⟦f⟧}{\\partial x}$"),
    ("Tổng  Σ", "\n$$\\sum_{i=1}^{n} ⟦a_i⟧$$\n"),
    ("Tích phân  ∫", "\n$$\\int_{a}^{b} ⟦f(x)⟧\\,dx$$\n"),
    ("Giới hạn", "\n$$\\lim_{x \\to 0} ⟦f(x)⟧$$\n"),
    ("Ma trận 2×2", "\n$$\\begin{pmatrix} ⟦a⟧ & b \\\\ c & d \\end{pmatrix}$$\n"),
    ("Hệ phương trình", "\n$$\\begin{cases} ⟦x + y = 1⟧ \\\\ x - y = 0 \\end{cases}$$\n"),
    ("Nghiệm PT bậc hai", "\n$$x = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}$$\n"),
    ("Ngoặc co giãn", "$\\left( ⟦x⟧ \\right)$"),
    ("Nhiều dòng (aligned)", "\n$$\\begin{aligned} ⟦a⟧ &= b + c \\\\ &= d \\end{aligned}$$\n"),
];

const SYMBOLS: &[(&str, &[&str])] = &[
    ("Hy Lạp", &["α", "β", "γ", "δ", "ε", "ζ", "η", "θ", "λ", "μ", "π", "ρ", "σ", "τ", "φ", "ω", "Γ", "Δ", "Θ", "Λ", "Σ", "Φ", "Ψ", "Ω"]),
    ("Toán tử", &["±", "×", "÷", "≤", "≥", "≠", "≈", "≡", "∞", "∑", "∏", "∫", "√", "∂", "∇", "∈", "∉", "⊂", "∪", "∩", "→", "⇒", "⇔", "°", "²", "³", "½", "¼", "‰", "µ", "Ω", "…"]),
    ("Đơn vị kỹ thuật", &["°C", "°F", "mm/yr", "mpy", "mV", "V_CSE", "MPa", "bar", "kPa", "µm", "Ω·cm", "‰", "N/mm²", "Ø", "kg/m³", "m³/h", "≤0.8", "±5%"]),
];

impl App {
    // ---------------------------------------------------------------- tep gan day
    pub fn push_recent(&mut self, path: &Path) {
        let s = path.to_string_lossy().into_owned();
        self.recent.retain(|x| x != &s);
        self.recent.insert(0, s);
        self.recent.truncate(MAX_RECENT);
        self.persist_session();
    }

    fn open_recent(&mut self, p: &str) {
        let path = PathBuf::from(p);
        if !path.exists() {
            self.status = format!("Tệp không còn tồn tại: {p}");
            self.recent.retain(|x| x != p);
            self.persist_session();
            return;
        }
        self.open_path(&path);
    }

    fn reopen_closed(&mut self) {
        if let Some(p) = self.closed.pop() {
            self.open_path(&p);
        } else {
            self.status = "Không có tab nào đã đóng để mở lại.".into();
        }
    }

    pub fn tick_autosave(&mut self) {
        if !self.autosave || self.last_autosave.elapsed() < Duration::from_secs(30) {
            return;
        }
        self.last_autosave = Instant::now();
        let idxs: Vec<usize> = (0..self.docs.len()).filter(|&i| self.docs[i].dirty() && self.docs[i].path.is_some()).collect();
        let mut n = 0;
        for i in idxs {
            if self.save_doc(i, false) {
                n += 1;
            }
        }
        if n > 0 {
            self.status = format!("Đã tự động lưu {n} tệp");
        }
    }

    pub fn handle_extra_keys(&mut self, ctx: &egui::Context) {
        // Sua loi B1: da xoa Ctrl+P trung lap tai day (chi giu 1 noi duy nhat trong main.rs voi !shift)
        let (reopen, f11, fix, f1, esc) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::T) && i.modifiers.ctrl && i.modifiers.shift,
                i.key_pressed(egui::Key::F11),
                i.key_pressed(egui::Key::F) && i.modifiers.ctrl && i.modifiers.shift,
                i.key_pressed(egui::Key::F1),
                i.key_pressed(egui::Key::Escape),
            )
        });
        if reopen {
            self.reopen_closed();
        }
        if f11 {
            self.fullscreen = !self.fullscreen;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
        }
        if fix {
            self.open_fixer();
        }
        if f1 {
            self.dialog = Some(Dialog::Shortcuts);
        }
        if esc && self.dialog.is_some() {
            self.dialog = None;
        }
    }

    // ---------------------------------------------------------------- chen van ban
    fn ensure_editable(&mut self) {
        if self.view == ViewMode::Preview {
            self.set_view_mode(ViewMode::Split);
        }
    }

    /// Chen doan van ban tai con tro. `⟦…⟧` danh dau vung se duoc chon sau khi chen.
    pub fn insert_snippet(&mut self, snippet: &str) {
        self.ensure_editable();
        let Some(doc) = self.docs.get_mut(self.active) else { return };
        doc.push_undo();
        let id = doc.id;
        let (a, b) = sel_text(doc);
        let selected = if a < b { Some(slice_chars(&doc.text, a, b)) } else { None };
        let mut s = snippet.to_string();
        let (mut sa, mut sb) = (None, None);
        // vung chon hien tai thay the placeholder
        if let Some(sel) = &selected {
            if let (Some(p), Some(q)) = (s.find('⟦'), s.find('⟧')) {
                s = format!("{}{}{}", &s[..p], sel, &s[q + '⟧'.len_utf8()..]);
            }
        } else if let (Some(p), Some(q)) = (s.find('⟦'), s.find('⟧')) {
            let start = s[..p].chars().count();
            let len = s[p + '⟦'.len_utf8()..q].chars().count();
            sa = Some(start);
            sb = Some(start + len);
            s = format!("{}{}{}", &s[..p], &s[p + '⟦'.len_utf8()..q], &s[q + '⟧'.len_utf8()..]);
        }
        let n = s.chars().count();
        replace_char_range(&mut doc.text, a, b, &s);
        let (ca, cb) = match (sa, sb) {
            (Some(x), Some(y)) => (a + x, a + y),
            _ => (a + n, a + n),
        };
        doc.sel_start = ca;
        doc.sel_end = cb;
        doc.cursor_char = cb;
        doc.push_undo();
        self.find_goto = Some((id, ca, cb));
    }

    fn wrap_selection(&mut self, before: &str, after: &str, placeholder: &str) {
        self.ensure_editable();
        let Some(doc) = self.docs.get_mut(self.active) else { return };
        doc.push_undo();
        let id = doc.id;
        let (a, b) = sel_text(doc);
        let (ca, cb);
        if a < b {
            let sel = slice_chars(&doc.text, a, b);
            let s = format!("{before}{sel}{after}");
            let n = s.chars().count();
            replace_char_range(&mut doc.text, a, b, &s);
            ca = a + n;
            cb = a + n;
        } else {
            let s = format!("{before}{placeholder}{after}");
            replace_char_range(&mut doc.text, a, a, &s);
            ca = a + before.chars().count();
            cb = ca + placeholder.chars().count();
        }
        doc.sel_start = ca;
        doc.sel_end = cb;
        doc.cursor_char = cb;
        doc.push_undo();
        self.find_goto = Some((id, ca, cb));
    }

    fn insert_image_from_disk(&mut self) {
        let Some(p) = rfd::FileDialog::new().set_title("Chọn ảnh để chèn").add_filter("Ảnh", &["png", "jpg", "jpeg", "gif", "bmp", "webp"]).pick_file() else {
            return;
        };
        let doc_dir = self.docs.get(self.active).and_then(|d| d.path.as_ref()).and_then(|x| x.parent().map(|y| y.to_path_buf()));
        let rel = match &doc_dir {
            Some(d) => p.strip_prefix(d).map(|r| r.to_path_buf()).unwrap_or_else(|_| p.clone()),
            None => p.clone(),
        };
        let mut path_txt = rel.to_string_lossy().replace('\\', "/");
        if path_txt.contains(' ') {
            path_txt = path_txt.replace(' ', "%20");
        }
        let alt = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        self.insert_snippet(&format!("\n![{alt}]({path_txt})\n"));
    }

    fn insert_toc(&mut self) {
        let Some(doc) = self.docs.get(self.active) else { return };
        if doc.toc.is_empty() {
            self.status = "Tài liệu chưa có tiêu đề để tạo mục lục.".into();
            return;
        }
        let min = doc.toc.iter().map(|e| e.level).min().unwrap_or(1);
        let mut s = String::from("\n## Mục lục\n\n");
        for e in &doc.toc {
            s.push_str(&"  ".repeat((e.level - min) as usize));
            s.push_str(&format!("- [{}](#{})\n", e.title, slugify(&e.title)));
        }
        s.push('\n');
        self.insert_snippet(&s);
    }

    fn format_table(&mut self) {
        self.ensure_editable();
        let Some(doc) = self.docs.get_mut(self.active) else { return };
        let id = doc.id;
        let lines: Vec<String> = doc.text.split('\n').map(|l| l.to_string()).collect();
        let before: String = doc.text.chars().take(doc.cursor_char).collect();
        let cur_line = before.matches('\n').count();
        let is_t = |l: &str| {
            let t = l.trim();
            t.starts_with('|') && t.matches('|').count() >= 2
        };
        if cur_line >= lines.len() || !is_t(&lines[cur_line]) {
            self.status = "Đặt con trỏ vào một dòng của bảng rồi bấm lại.".into();
            return;
        }
        let mut a = cur_line;
        while a > 0 && is_t(&lines[a - 1]) {
            a -= 1;
        }
        let mut b = cur_line;
        while b + 1 < lines.len() && is_t(&lines[b + 1]) {
            b += 1;
        }
        let aligned = align_table_lines(&lines[a..=b]);
        let mut all = lines.clone();
        all.splice(a..=b, aligned);
        let new_text = all.join("\n");
        if new_text == doc.text {
            self.status = "Bảng đã được căn chỉnh sẵn.".into();
            return;
        }
        doc.push_undo();
        doc.text = new_text;
        doc.push_undo();
        let off: usize = lines[..a].iter().map(|l| l.chars().count() + 1).sum();
        doc.cursor_char = off;
        doc.sel_start = off;
        doc.sel_end = off;
        self.find_goto = Some((id, off, off));
        self.status = format!("Đã căn chỉnh bảng ({} dòng).", b - a + 1);
    }

    #[allow(dead_code)]
    fn change_case(&mut self, mode: CaseMode) {
        let Some(doc) = self.docs.get_mut(self.active) else { return };
        let (a, b) = sel_text(doc);
        if a >= b {
            self.status = "Hãy bôi chọn đoạn văn bản cần đổi chữ.".into();
            return;
        }
        self.ensure_editable();
        let Some(doc) = self.docs.get_mut(self.active) else { return };
        let id = doc.id;
        let sel = slice_chars(&doc.text, a, b);
        let out = match mode {
            CaseMode::Upper => sel.to_uppercase(),
            CaseMode::Lower => sel.to_lowercase(),
            CaseMode::Title => {
                let mut r = String::new();
                let mut up = true;
                for c in sel.chars() {
                    if c.is_whitespace() {
                        up = true;
                        r.push(c);
                    } else if up {
                        r.extend(c.to_uppercase());
                        up = false;
                    } else {
                        r.extend(c.to_lowercase());
                    }
                }
                r
            }
        };
        let n = out.chars().count();
        replace_char_range(&mut doc.text, a, b, &out);
        doc.sel_start = a;
        doc.sel_end = a + n;
        doc.cursor_char = a + n;
        self.find_goto = Some((id, a, a + n));
    }

    pub fn goto_anchor(&mut self, ctx: &egui::Context, anchor: &str) {
        let want = slugify(&percent_decode(anchor));
        let Some(doc) = self.docs.get(self.active) else { return };
        if let Some(e) = doc.toc.iter().find(|e| slugify(&e.title) == want) {
            let off = e.char_offset;
            let id = doc.id;
            ctx.data_mut(|d| d.insert_temp(egui::Id::new("preview-scroll-target"), off));
            self.toc_goto = Some((id, off));
            ctx.request_repaint();
        } else {
            self.status = format!("Không tìm thấy mục: #{anchor}");
        }
    }

    pub fn goto_line(&mut self, line1: usize) {
        if matches!(self.view, ViewMode::Preview) {
            self.set_view_mode(ViewMode::Split);
        }
        let Some(doc) = self.docs.get(self.active) else { return };
        let id = doc.id;
        let mut off = 0usize;
        for (i, l) in doc.text.split('\n').enumerate() {
            if i + 1 >= line1 {
                let len = l.chars().count();
                self.find_goto = Some((id, off, off + len));
                self.toc_goto = None;
                return;
            }
            off += l.chars().count() + 1;
        }
    }

    // ---------------------------------------------------------------- xuat
    pub fn build_html(&self, auto_print: bool) -> Option<String> {
        let doc = self.docs.get(self.active)?;
        let title = doc.path.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Tài liệu".into());
        let doc_dir = doc.path.as_ref().and_then(|p| p.parent().map(|x| x.to_path_buf())).unwrap_or_else(|| PathBuf::from("."));
        let init_theme = match self.theme_mode { 1 => "sepia", 2 => "dark", _ => "light" };
        Some(html_from_markdown_rich(&doc.text, &title, auto_print, &doc_dir, init_theme, !auto_print))
    }

    pub fn export_html(&mut self) {
        let Some(html) = self.build_html(false) else { return };
        let Some(doc) = self.docs.get(self.active) else { return };
        let default_name = doc.path.as_ref().and_then(|p| p.file_stem()).map(|s| format!("{}.html", s.to_string_lossy())).unwrap_or_else(|| "tai-lieu.html".into());
        if let Some(p) = rfd::FileDialog::new().set_title("Xuất HTML").set_file_name(default_name).add_filter("HTML", &["html", "htm"]).save_file() {
            match std::fs::write(&p, html) {
                Ok(()) => self.status = format!("Đã xuất HTML: {}", p.display()),
                Err(e) => self.status = format!("Lỗi xuất HTML: {e}"),
            }
        }
    }

    fn export_txt(&mut self) {
        let Some(doc) = self.docs.get(self.active) else { return };
        let mut t = String::new();
        ast_to_text(&doc.ast, &mut t, 0);
        let default_name = doc.path.as_ref().and_then(|p| p.file_stem()).map(|s| format!("{}.txt", s.to_string_lossy())).unwrap_or_else(|| "tai-lieu.txt".into());
        if let Some(p) = rfd::FileDialog::new().set_title("Xuất văn bản thuần").set_file_name(default_name).add_filter("Văn bản", &["txt"]).save_file() {
            match std::fs::write(&p, t.trim_end().to_string() + "\n") {
                Ok(()) => self.status = format!("Đã xuất TXT: {}", p.display()),
                Err(e) => self.status = format!("Lỗi xuất TXT: {e}"),
            }
        }
    }

    pub fn export_md(&mut self) {
        let Some(doc) = self.docs.get(self.active) else { return };
        let default_name = doc.path.as_ref().and_then(|p| p.file_stem()).map(|s| format!("{}.md", s.to_string_lossy())).unwrap_or_else(|| "tai-lieu.md".into());
        if let Some(p) = rfd::FileDialog::new()
            .set_title("Xuất bản sao Markdown (.md)")
            .set_file_name(default_name)
            .add_filter("Markdown", &["md", "markdown"])
            .save_file()
        {
            match std::fs::write(&p, &doc.text) {
                Ok(()) => self.status = format!("Đã xuất MD: {}", p.display()),
                Err(e) => self.status = format!("Lỗi xuất MD: {e}"),
            }
        }
    }

    /// Xuat PDF sach truc tiep qua Edge/Chrome headless (--no-pdf-header-footer); du phong mo trinh duyet.
    pub fn export_pdf_direct(&mut self, ctx: &egui::Context) {
        if crate::export::find_browser_for_pdf().is_none() {
            self.export_pdf(ctx);
            return;
        }
        let Some(doc) = self.docs.get(self.active) else { return };
        let stem = doc.path.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "tai-lieu".into());
        let doc_dir = doc.path.as_ref().and_then(|p| p.parent().map(|x| x.to_path_buf())).unwrap_or_else(|| PathBuf::from("."));
        let html = html_from_markdown_rich(&doc.text, &stem, false, &doc_dir, "light", false);
        if let Some(out_pdf) = rfd::FileDialog::new()
            .set_title("Xuất PDF sạch (không dính đường dẫn file:///)")
            .set_file_name(format!("{stem}.pdf"))
            .add_filter("PDF", &["pdf"])
            .save_file()
        {
            match crate::export::export_clean_pdf(&html, &out_pdf) {
                Ok(()) => self.status = format!("Đã xuất PDF sạch: {}", out_pdf.display()),
                Err(e) => self.status = format!("Lỗi xuất PDF: {e}"),
            }
        }
    }

    /// In / lưu PDF dự phòng: mở bản HTML trong trình duyệt mặc định, hộp thoại In tự bật.
    pub fn export_pdf(&mut self, ctx: &egui::Context) {
        let Some(html) = self.build_html(true) else { return };
        let dir = std::env::temp_dir().join("MarkdownTabs");
        let _ = std::fs::create_dir_all(&dir);
        let file = dir.join("in-pdf.html");
        match std::fs::write(&file, html) {
            Ok(()) => {
                let p = file.to_string_lossy().replace('\\', "/");
                let url = format!("file:///{}", docx::encode_uri(p.trim_start_matches('/')));
                ctx.open_url(egui::OpenUrl { url, new_tab: true });
                self.status = "Đã mở trình duyệt — chọn \"Lưu thành PDF\" trong hộp thoại In.".into();
            }
            Err(e) => self.status = format!("Không tạo được bản in: {e}"),
        }
    }

    fn copy_html(&mut self, ctx: &egui::Context) {
        if let Some(html) = self.build_html(false) {
            ctx.copy_text(html);
            self.status = "Đã sao chép HTML vào clipboard.".into();
        }
    }

    pub fn export_docx(&mut self) {
        self.docx_dlg_open = true;
    }

    fn run_export_docx_now(&mut self) {
        let Some(doc) = self.docs.get(self.active) else { return };
        let doc_dir = doc.path.as_ref().and_then(|p| p.parent().map(|x| x.to_path_buf())).unwrap_or_else(|| PathBuf::from("."));
        let stem = doc.path.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "Tài liệu".into());
        let Some(bytes) = docx::build_with_opts(&doc.ast, &doc_dir, &stem, VERSION, &self.docx_opts) else {
            self.status = "Lỗi khi tạo file DOCX.".into();
            return;
        };
        if let Some(path) = rfd::FileDialog::new().set_title("Xuất file DOCX").add_filter("Word", &["docx"]).set_file_name(format!("{stem}.docx")).save_file() {
            match std::fs::write(&path, &bytes) {
                Ok(()) => {
                    self.persist_session();
                    self.status = format!("Đã xuất DOCX: {}", path.display());
                }
                Err(e) => self.status = format!("Lỗi ghi DOCX: {e}"),
            }
        }
    }

    // ---------------------------------------------------------------- sua loi
    pub fn open_fixer(&mut self) {
        if let Some(doc) = self.docs.get(self.active) {
            let (tc, vn, uni) = fixer::detect_legacy(&doc.text);
            self.fx_hint = String::new();
            if uni < 3 && tc >= 4 && tc >= vn {
                self.fx_opts.legacy = fixer::Legacy::Tcvn3;
                self.fx_hint = format!("Phát hiện {tc} ký tự giống font cũ TCVN3 (.VnTime) — đã chọn chuyển sang Unicode.");
            } else if uni < 3 && vn >= 4 {
                self.fx_opts.legacy = fixer::Legacy::Vni;
                self.fx_hint = format!("Phát hiện {vn} cặp ký tự giống font cũ VNI — đã chọn chuyển sang Unicode.");
            } else {
                self.fx_opts.legacy = fixer::Legacy::None;
            }
        }
        self.fx_dirty = true;
        self.dialog = Some(Dialog::Fixer);
    }

    fn apply_fixes(&mut self, o: fixer::Opts) {
        let Some(doc) = self.docs.get_mut(self.active) else { return };
        let (new_text, changes) = fixer::fix(&doc.text, &o);
        if new_text == doc.text {
            self.status = "Không có gì cần sửa.".into();
            return;
        }
        let total: usize = changes.iter().map(|c| c.count).sum();
        doc.push_undo();
        self.fx_undo = Some((doc.id, doc.text.clone()));
        doc.text = new_text;
        doc.push_undo();
        self.status = format!("Đã sửa {} nhóm lỗi ({} chỗ). Có thể bấm \"Hoàn tác lần sửa\".", changes.len(), total);
        self.fx_dirty = true;
    }

    fn quick_fix(&mut self) {
        let mut o = fixer::Opts::recommended();
        if let Some(doc) = self.docs.get(self.active) {
            let (tc, vn, uni) = fixer::detect_legacy(&doc.text);
            if uni < 3 && tc >= 4 && tc >= vn {
                o.legacy = fixer::Legacy::Tcvn3;
            } else if uni < 3 && vn >= 4 {
                o.legacy = fixer::Legacy::Vni;
            }
        }
        self.apply_fixes(o);
    }

    fn undo_fix(&mut self) {
        if let Some((id, old)) = self.fx_undo.take() {
            if let Some(doc) = self.docs.iter_mut().find(|d| d.id == id) {
                doc.text = old;
                self.status = "Đã hoàn tác lần sửa lỗi gần nhất.".into();
                self.fx_dirty = true;
            }
        }
    }

    pub fn run_formula_check(&mut self) {
        if let Some(doc) = self.docs.get(self.active) {
            self.fm_result = Some(fixer::check_formulas(&doc.text));
        }
        self.dialog = Some(Dialog::Formulas);
    }

    // ---------------------------------------------------------------- UI: nut ribbon
    fn open_dialog_files(&mut self) {
        if let Some(files) = rfd::FileDialog::new()
            .set_title("Mở file (chọn được nhiều file)")
            .add_filter("Markdown", &["md", "markdown", "mdown", "mkd", "txt"])
            .pick_files()
        {
            for f in files {
                self.open_path(&f);
            }
        }
    }

    fn request_exit(&mut self, ctx: &egui::Context) {
        if self.docs.iter().any(|d| d.dirty()) {
            self.close_req = Some(CloseReq::Exit);
        } else {
            self.allow_exit = true;
            self.persist_session();
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    pub fn ui_ribbon(&mut self, ctx: &egui::Context) {
        let dark = self.dark;
        let sepia = is_sepia();
        let pal = ui_tokens::palette(dark, sepia);
        let ac = accent(dark);
        let on_ac = ui_tokens::on_accent(dark);
        let wide = ctx.screen_rect().width();

        // ---- HANG 1 (HEADER HIEN DAI KIEU FRAGMA-UI): [M] + PILL TABS + "+" + TIM LENH + SLIDING SEGMENTED + MAU + THEME + ZEN ----
        egui::TopBottomPanel::top("unified-header")
            .frame(
                egui::Frame::default()
                    .fill(pal.tabstrip)
                    .stroke(egui::Stroke::new(1.0_f32, pal.hairline))
                    .inner_margin(egui::Margin { left: 10.0, right: 10.0, top: 6.0, bottom: 5.0 }),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(6.0, 0.0);

                    // Nut logo [M] bo tron tinh te de an/hien thanh ben (Muc luc / Thu muc)
                    let (mrect, mresp) = ui.allocate_exact_size(egui::vec2(29.0, 29.0), egui::Sense::click());
                    let mhov = ui_tokens::smooth_hover(ctx, egui::Id::new("brand-m-hov"), mresp.hovered());
                    let mbg = mix(ac, if dark { Color32::WHITE } else { Color32::BLACK }, mhov * 0.12);
                    ui.painter().rect_filled(mrect, egui::Rounding::same(8.5), mbg);
                    if self.show_toc {
                        ui.painter().rect_stroke(mrect, egui::Rounding::same(8.5), egui::Stroke::new(1.0_f32, ac.gamma_multiply(0.35)));
                    }
                    ui.painter().text(
                        mrect.center(),
                        egui::Align2::CENTER_CENTER,
                        "M",
                        FontId::new(15.0, egui::FontFamily::Name("InterSemiBold".into())),
                        on_ac,
                    );
                    if mresp
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(format!("Markdown Tabs v{VERSION} — Bấm để ẩn/hiện thanh bên"))
                        .clicked()
                    {
                        self.show_toc = !self.show_toc;
                    }

                    // Cum phai: do do rong thuc tu khung truoc
                    let compact = wide < 1120.0;
                    let measured_r = ctx
                        .data(|d| d.get_temp::<f32>(egui::Id::new("header-right-w")))
                        .unwrap_or(if compact { 330.0 } else { 540.0 });
                    let tab_area_w = (ui.available_width() - measured_r - 12.0).max(120.0);

                    ui.allocate_ui_with_layout(
                        egui::vec2(tab_area_w, 30.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            let scroll_max_w = (tab_area_w - 32.0).max(80.0);
                            egui::ScrollArea::horizontal()
                                .id_salt("unified-tabs-scroll")
                                .max_width(scroll_max_w)
                                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                                .auto_shrink([true, true])
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 5.0;
                                        let mut to_close: Option<usize> = None;
                                        let mut to_select: Option<usize> = None;
                                        let mut swap_tabs: Option<(usize, usize)> = None;
                                        let mut active_tab_rect: Option<egui::Rect> = None;
                                        let mut order: Vec<usize> = (0..self.docs.len()).collect();
                                        order.sort_by_key(|&i| if self.docs[i].pinned { 0u8 } else { 1u8 });
                                        let mut drag_from: Option<usize> = ui.ctx().data(|d| d.get_temp(egui::Id::new("tab-drag-src")));
                                        for (pos_idx, &i) in order.iter().enumerate() {
                                            let doc = &self.docs[i];
                                            let pinned = doc.pinned;
                                            let base = doc
                                                .path
                                                .as_ref()
                                                .and_then(|p| p.file_name().map(|f| f.to_string_lossy().into_owned()))
                                                .unwrap_or_else(|| "Tài liệu mới".into());
                                            let dirty = doc.dirty();
                                            let selected = i == self.active;
                                            let full_name = doc.path.as_ref().map(|p| p.display().to_string());
                                            let max_ch = if pinned { 12 } else if selected { 22 } else if self.docs.len() >= 3 { 14 } else { 20 };
                                            let base = if base.chars().count() > max_ch {
                                                format!("{}…", base.chars().take(max_ch - 1).collect::<String>())
                                            } else {
                                                base
                                            };
                                            let tab_hovered = ui.ctx().data(|d| d.get_temp::<bool>(egui::Id::new(("tab-hov-flag", doc.id)))).unwrap_or(false);
                                            let ht = ui_tokens::smooth_hover(ctx, egui::Id::new(("tab-hov-anim", doc.id)), tab_hovered && !selected);
                                            let tab_bg = if selected {
                                                pal.elevated
                                            } else if ht > 0.01 {
                                                mix(Color32::TRANSPARENT, pal.elevated, ht * 0.65)
                                            } else {
                                                Color32::TRANSPARENT
                                            };
                                            let tab_stroke = if selected {
                                                egui::Stroke::new(1.0_f32, pal.hairline_strong)
                                            } else if ht > 0.01 {
                                                egui::Stroke::new(1.0_f32, pal.hairline.gamma_multiply(ht))
                                            } else {
                                                egui::Stroke::NONE
                                            };
                                            let frame = egui::Frame::default()
                                                .fill(tab_bg)
                                                .stroke(tab_stroke)
                                                .rounding(egui::Rounding::same(8.0))
                                                .inner_margin(egui::Margin::symmetric(9.0, 4.0));
                                            let tab_out = frame.show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.spacing_mut().item_spacing.x = 5.0;
                                                    if pinned {
                                                        let (ir, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
                                                        ui.painter().circle_filled(ir.center(), 3.6, ac);
                                                    } else {
                                                        let (ir, _) = ui.allocate_exact_size(egui::vec2(13.5, 13.5), egui::Sense::hover());
                                                        let ic_col = if selected { ac } else { pal.ink_subtle };
                                                        icons::paint(ui.painter(), ir, "file", ic_col);
                                                    }
                                                    if dirty {
                                                        let (dot, _) = ui.allocate_exact_size(egui::vec2(7.0, 7.0), egui::Sense::hover());
                                                        let dcol = if dark { ui_tokens::STATUS_DIRTY_DARK } else { ui_tokens::STATUS_DIRTY_LIGHT };
                                                        ui.painter().circle_filled(dot.center(), 3.1, dcol);
                                                    }
                                                    let txt = RichText::new(&base)
                                                        .size(12.5)
                                                        .font(FontId::new(
                                                            12.5,
                                                            if selected { egui::FontFamily::Name("InterSemiBold".into()) } else { egui::FontFamily::Proportional },
                                                        ))
                                                        .color(if selected { pal.ink } else { mix(pal.ink_muted, pal.ink, ht) });
                                                    let lab = ui.add(egui::Label::new(txt).sense(egui::Sense::click()))
                                                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                                                    let lab = match &full_name {
                                                        Some(f) => lab.on_hover_text(f),
                                                        None => lab,
                                                    };
                                                    if lab.clicked() {
                                                        to_select = Some(i);
                                                    }
                                                    if !pinned {
                                                        let xr = ui
                                                            .add(
                                                                egui::Button::new(
                                                                    RichText::new("×").size(13.0).color(if selected || ht > 0.2 { pal.ink_muted } else { pal.ink_subtle.gamma_multiply(0.55) }),
                                                                )
                                                                .frame(false)
                                                                .min_size(egui::vec2(16.0, 16.0)),
                                                            )
                                                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                                                            .on_hover_text("Đóng tab (Ctrl+W)");
                                                        if xr.clicked() {
                                                            to_close = Some(i);
                                                        }
                                                    }
                                                });
                                            });
                                            let tab_rect = tab_out.response.rect;
                                            let is_hov_now = ui.rect_contains_pointer(tab_rect);
                                            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("tab-hov-flag", doc.id)), is_hov_now));
                                            if selected {
                                                active_tab_rect = Some(tab_rect);
                                                let key = egui::Id::new("last-scrolled-tab");
                                                let prev: Option<(u64, usize)> = ctx.data(|d| d.get_temp(key));
                                                let cur = (doc.id, self.docs.len());
                                                if prev != Some(cur) {
                                                    tab_out.response.scroll_to_me(Some(egui::Align::Max));
                                                    ctx.data_mut(|d| d.insert_temp(key, cur));
                                                }
                                            }
                                            let x_pad = if pinned { 0.0 } else { 22.0 };
                                            let body_rect = egui::Rect::from_min_max(
                                                tab_rect.min,
                                                egui::pos2((tab_rect.max.x - x_pad).max(tab_rect.min.x + 12.0), tab_rect.max.y),
                                            );
                                            let tab_sense = ui.interact(body_rect, ui.make_persistent_id(("tab-hit", i)), egui::Sense::click_and_drag())
                                                .on_hover_cursor(egui::CursorIcon::PointingHand);
                                            if tab_sense.drag_started() {
                                                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("tab-drag-src"), i));
                                                drag_from = Some(i);
                                            }
                                            if let Some(src) = drag_from {
                                                if src != i && ui.rect_contains_pointer(tab_rect) && !ui.input(|inp| inp.pointer.any_down()) {
                                                    swap_tabs = Some((src, i));
                                                } else if src != i && ui.rect_contains_pointer(tab_rect) {
                                                    ui.painter().line_segment(
                                                        [tab_rect.left_top() + egui::vec2(-2.0, 2.0), tab_rect.left_bottom() + egui::vec2(-2.0, -2.0)],
                                                        egui::Stroke::new(2.5_f32, ac),
                                                    );
                                                }
                                            }
                                            if tab_sense.clicked() {
                                                to_select = Some(i);
                                            }
                                            if !pinned && tab_sense.middle_clicked() {
                                                to_close = Some(i);
                                            }
                                            let mut close_others = false;
                                            let mut close_right = false;
                                            let mut toggle_pin = false;
                                            let mut req_rename = false;
                                            let mut reveal_file = false;
                                            let mut copy_path: Option<String> = None;
                                            tab_sense.context_menu(|ui| {
                                                if ui.button(if pinned { "Bỏ ghim tab" } else { "Ghim tab lên đầu" }).clicked() {
                                                    toggle_pin = true;
                                                    ui.close_menu();
                                                }
                                                if full_name.is_some() {
                                                    if ui.button("Đổi tên tệp…").clicked() {
                                                        req_rename = true;
                                                        ui.close_menu();
                                                    }
                                                    if ui.button("Mở thư mục chứa tệp").clicked() {
                                                        reveal_file = true;
                                                        ui.close_menu();
                                                    }
                                                    if ui.button("Sao chép đường dẫn").clicked() {
                                                        copy_path = full_name.clone();
                                                        ui.close_menu();
                                                    }
                                                }
                                                ui.separator();
                                                if !pinned && ui.button("Đóng tab này").clicked() {
                                                    to_close = Some(i);
                                                    ui.close_menu();
                                                }
                                                if ui.button("Đóng các tab khác").clicked() {
                                                    close_others = true;
                                                    ui.close_menu();
                                                }
                                                if ui.button("Đóng các tab bên phải").clicked() {
                                                    close_right = true;
                                                    ui.close_menu();
                                                }
                                            });
                                            if toggle_pin {
                                                self.docs[i].pinned = !self.docs[i].pinned;
                                                if let Some(p) = &self.docs[i].path {
                                                    let k = crate::norm_path_key(p);
                                                    if self.docs[i].pinned { self.pinned_keys.insert(k); } else { self.pinned_keys.remove(&k); }
                                                }
                                                self.persist_session();
                                            }
                                            if req_rename {
                                                if let Some(p) = &self.docs[i].path {
                                                    let cur = p.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
                                                    self.rename_req = Some((i, cur));
                                                }
                                            }
                                            if reveal_file {
                                                if let Some(p) = &self.docs[i].path {
                                                    crate::workspace::reveal_in_explorer(p);
                                                }
                                            }
                                            if let Some(fp) = copy_path {
                                                ctx.copy_text(fp);
                                                self.status = "Đã sao chép đường dẫn tệp.".into();
                                            }
                                            if close_others {
                                                let keep_id = self.docs[i].id;
                                                let dirty_kept = self.docs.iter().filter(|d| d.id != keep_id && (d.dirty() || d.pinned)).count();
                                                self.docs.retain(|d| d.id == keep_id || d.dirty() || d.pinned);
                                                let new_idx = self.docs.iter().position(|d| d.id == keep_id).unwrap_or(0);
                                                self.switch_to_tab(new_idx);
                                                self.persist_session();
                                                if dirty_kept > 0 {
                                                    self.status = format!("Đã đóng các tab khác (giữ lại {dirty_kept} tab ghim/chưa lưu).");
                                                }
                                                break;
                                            }
                                            if close_right {
                                                let right_ids: std::collections::HashSet<u64> = order.iter().skip(pos_idx + 1).map(|&ri| self.docs[ri].id).collect();
                                                let keep_id = self.docs[self.active].id;
                                                self.docs.retain(|d| !right_ids.contains(&d.id) || d.dirty() || d.pinned);
                                                let new_idx = self.docs.iter().position(|d| d.id == keep_id).unwrap_or(0);
                                                self.switch_to_tab(new_idx);
                                                self.persist_session();
                                                break;
                                            }
                                        }
                                        // Thanh nhan truot muot tren vien duoi tab dang chon (ve tren cung nen tab)
                                        if let Some(ar) = active_tab_rect {
                                            let (sx, sw) = ui_tokens::smooth_slide(ctx, "active-tab-line", ar.left() + 8.0, (ar.width() - 16.0).max(16.0));
                                            let y = ar.bottom() - 1.2;
                                            ui.painter().rect_filled(
                                                egui::Rect::from_min_size(egui::pos2(sx, y - 1.1), egui::vec2(sw, 2.2)),
                                                1.1,
                                                ac,
                                            );
                                        }
                                        if let Some((a, b)) = swap_tabs {
                                            if a < self.docs.len() && b < self.docs.len() {
                                                let active_id = self.docs[self.active].id;
                                                let item = self.docs.remove(a);
                                                self.docs.insert(b, item);
                                                self.active = self.docs.iter().position(|d| d.id == active_id).unwrap_or(0);
                                                self.persist_session();
                                            }
                                            ui.ctx().data_mut(|d| d.remove::<usize>(egui::Id::new("tab-drag-src")));
                                        } else if !ui.input(|inp| inp.pointer.any_down()) {
                                            ui.ctx().data_mut(|d| d.remove::<usize>(egui::Id::new("tab-drag-src")));
                                        }
                                        if let Some(i) = to_select {
                                            self.switch_to_tab(i);
                                            self.persist_session();
                                        }
                                        if let Some(i) = to_close {
                                            if self.docs.get(i).map(|d| d.dirty()).unwrap_or(false) {
                                                self.close_req = Some(CloseReq::Tab(i));
                                            } else {
                                                self.close_tab_now(i);
                                            }
                                        }
                                    });
                                });
                            if ibtn_w(ui, "plus", "Tab mới (Ctrl+N)", 0.0, true, false, 26.0).clicked() {
                                self.new_doc();
                            }
                        },
                    );

                    // Cum dieu khien ben phai (tu do do rong thuc luu vao ctx.data)
                    let mut right_used_w = 0.0_f32;
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let start_x = ui.cursor().max.x;
                        let ztip = if self.zen_mode { "Thoát chế độ Tập trung (Zen)" } else { "Chế độ Tập trung / Zen" };
                        if ibtn(ui, "maximize", ztip, 0.0, true, self.zen_mode).clicked() {
                            self.zen_mode = !self.zen_mode;
                        }
                        let (icon, tip) = match self.theme_mode {
                            0 => ("sun", "Giao diện: Sáng — bấm để chuyển Giấy ấm (Sepia)"),
                            1 => ("book", "Giao diện: Giấy ấm — bấm để chuyển Tối (Obsidian)"),
                            _ => ("moon", "Giao diện: Tối — bấm để chuyển Sáng"),
                        };
                        if ibtn(ui, icon, tip, 0.0, true, false).clicked() {
                            let next = (self.theme_mode + 1) % 3;
                            self.set_theme_mode_app(ctx, next);
                        }
                        let mut picked_accent: Option<usize> = None;
                        let mut picked_theme: Option<u8> = None;
                        let mut picked_font: Option<&'static str> = None;
                        let mut picked_width: Option<&'static str> = None;
                        icon_menu(ui, "palette", "Tùy biến hiển thị (Giao diện, Màu, Font đọc, Độ rộng)", 0.0, |ui| {
                            ui.set_min_width(232.0);
                            ui.label(RichText::new("GIAO DIỆN ĐỌC").size(10.5).strong().color(pal.ink_subtle));
                            ui.add_space(2.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                if ui.selectable_label(self.theme_mode == 0, "Sáng").clicked() { picked_theme = Some(0); }
                                if ui.selectable_label(self.theme_mode == 1, "Giấy ấm").clicked() { picked_theme = Some(1); }
                                if ui.selectable_label(self.theme_mode == 2, "Tối").clicked() { picked_theme = Some(2); }
                            });
                            ui_tokens::soft_rule(ui, pal.hairline, 5.0);
                            ui.label(RichText::new("MÀU NHẤN").size(10.5).strong().color(pal.ink_subtle));
                            ui.add_space(2.0);
                            for (i, (name, light_c, bright_c)) in ACCENTS.iter().enumerate() {
                                let c = if dark { *bright_c } else { *light_c };
                                let sel = accent_index() == i;
                                let (rr, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width().max(180.0), 24.0), egui::Sense::click());
                                if sel || resp.hovered() {
                                    ui.painter().rect_filled(rr, 6.0, if sel { c.gamma_multiply(0.14) } else { pal.surface_muted });
                                }
                                let dot_c = egui::pos2(rr.left() + 12.0, rr.center().y);
                                ui.painter().circle_filled(dot_c, 5.5, c);
                                if sel {
                                    ui.painter().circle_stroke(dot_c, 7.5, egui::Stroke::new(1.5_f32, c));
                                }
                                ui.painter().text(
                                    egui::pos2(rr.left() + 26.0, rr.center().y),
                                    egui::Align2::LEFT_CENTER,
                                    *name,
                                    FontId::new(12.5, if sel { egui::FontFamily::Name("InterSemiBold".into()) } else { egui::FontFamily::Proportional }),
                                    if sel { pal.ink } else { pal.ink_muted },
                                );
                                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                    picked_accent = Some(i);
                                }
                            }
                            ui_tokens::soft_rule(ui, pal.hairline, 5.0);
                            ui.label(RichText::new("FONT ĐỌC").size(10.5).strong().color(pal.ink_subtle));
                            ui.add_space(2.0);
                            for (code, name) in [("sans", "Inter (Hiện đại)"), ("segoe", "Segoe UI (Chuẩn)"), ("serif", "Times New Roman")] {
                                let sel = self.reading_font == code;
                                if ui.selectable_label(sel, name).clicked() {
                                    picked_font = Some(code);
                                }
                            }
                            ui_tokens::soft_rule(ui, pal.hairline, 5.0);
                            ui.label(RichText::new("ĐỘ RỘNG TRANG").size(10.5).strong().color(pal.ink_subtle));
                            ui.add_space(2.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                if ui.selectable_label(self.page_width == "compact", "Gọn").clicked() { picked_width = Some("compact"); }
                                if ui.selectable_label(self.page_width == "comfortable", "Vừa").clicked() { picked_width = Some("comfortable"); }
                                if ui.selectable_label(self.page_width == "full", "Rộng").clicked() { picked_width = Some("full"); }
                            });
                            ui_tokens::soft_rule(ui, pal.hairline, 5.0);
                            if ui.button(if self.smart_edit { "✓ Soạn thảo thông minh: BẬT" } else { "Soạn thảo thông minh: Tắt" }).clicked() {
                                self.smart_edit = !self.smart_edit;
                                self.persist_session();
                            }
                            if ui.button(if self.ribbon_open { "Ẩn thanh công cụ" } else { "Hiện thanh công cụ" }).clicked() {
                                self.ribbon_open = !self.ribbon_open;
                                self.persist_session();
                            }
                            if ui.button(if self.show_toc { "Ẩn thanh bên" } else { "Hiện thanh bên" }).clicked() {
                                self.show_toc = !self.show_toc;
                                self.persist_session();
                            }
                        });
                        if let Some(m) = picked_theme {
                            self.set_theme_mode_app(ctx, m);
                        }
                        if let Some(i) = picked_accent {
                            set_accent_index(i);
                            apply_theme(ctx, self.dark);
                            self.persist_session();
                        }
                        if let Some(f) = picked_font {
                            self.reading_font = f.to_string();
                            self.persist_session();
                        }
                        if let Some(w) = picked_width {
                            self.page_width = w.to_string();
                            self.persist_session();
                        }
                        ui.add_space(3.0);
                        // Fragma-UI Sliding Segmented Control: Soan thao | Xem truoc | Chia doi
                        let bg_idx = ui.painter().add(egui::Shape::Noop);
                        let pill_idx = ui.painter().add(egui::Shape::Noop);
                        let mut union = egui::Rect::NOTHING;
                        let mut active_seg: Option<egui::Rect> = None;
                        for (mode, icon, label, tip) in [
                            (ViewMode::Split, "columns", "Chia đôi", "Soạn thảo và xem trước cạnh nhau (Ctrl+3) — lưu riêng cho tệp này"),
                            (ViewMode::Preview, "eye", "Xem trước", "Chỉ xem trước (Ctrl+2) — lưu riêng cho tệp này"),
                            (ViewMode::Edit, "edit", "Soạn thảo", "Chỉ soạn thảo (Ctrl+1) — lưu riêng cho tệp này"),
                        ] {
                            let is_sel = self.view == mode;
                            let (clicked, rect) = seg_btn(ui, icon, if compact { "" } else { label }, is_sel, tip);
                            union = union.union(rect);
                            if is_sel {
                                active_seg = Some(rect);
                            }
                            if clicked {
                                self.set_view_mode(mode);
                            }
                        }
                        let track_r = union.expand(3.0);
                        ui.painter().set(
                            bg_idx,
                            egui::Shape::rect_filled(track_r, egui::Rounding::same(9.5), pal.chrome),
                        );
                        if let Some(sr) = active_seg {
                            let (sx, sw) = ui_tokens::smooth_slide(ctx, "view-mode-pill", sr.left(), sr.width());
                            let pr = egui::Rect::from_min_size(egui::pos2(sx, sr.top()), egui::vec2(sw, sr.height()));
                            let pill_shape = egui::Shape::rect_filled(pr, egui::Rounding::same(7.0), pal.elevated);
                            let sh = ui_tokens::pill_shadow(dark, sepia).as_shape(pr, egui::Rounding::same(7.0));
                            ui.painter().set(
                                pill_idx,
                                egui::Shape::Vec(vec![
                                    sh.into(),
                                    pill_shape,
                                    egui::Shape::rect_stroke(pr, egui::Rounding::same(7.0), egui::Stroke::new(1.0_f32, pal.hairline)),
                                ]),
                            );
                        }
                        ui.add_space(4.0);
                        // Nut mo Bang lenh nhanh dang pill hien dai (co phim tat kbd cap khi du rong)
                        let cmd_w = if compact { 32.0 } else { 150.0 };
                        let (crect, cresp) = ui.allocate_exact_size(egui::vec2(cmd_w, 28.0), egui::Sense::click());
                        let chov = ui_tokens::smooth_hover(ctx, egui::Id::new("cmd-pill-hov"), cresp.hovered() || self.cmd_open);
                        let cbg = mix(pal.chrome, pal.elevated, chov * 0.8 + if self.cmd_open { 0.2 } else { 0.0 });
                        let cbd = mix(pal.hairline, ac, if self.cmd_open { 0.7 } else { chov * 0.45 });
                        ui.painter().rect_filled(crect, egui::Rounding::same(8.5), cbg);
                        ui.painter().rect_stroke(crect, egui::Rounding::same(8.5), egui::Stroke::new(1.0_f32, cbd));
                        let ic_col = mix(pal.ink_subtle, ac, chov);
                        if compact {
                            icons::paint(ui.painter(), egui::Rect::from_center_size(crect.center(), egui::vec2(14.5, 14.5)), "search", ic_col);
                        } else {
                            icons::paint(ui.painter(), egui::Rect::from_center_size(egui::pos2(crect.left() + 14.0, crect.center().y), egui::vec2(13.5, 13.5)), "search", ic_col);
                            ui.painter().text(
                                egui::pos2(crect.left() + 26.0, crect.center().y),
                                egui::Align2::LEFT_CENTER,
                                "Lệnh…",
                                FontId::new(12.0, egui::FontFamily::Proportional),
                                pal.ink_subtle,
                            );
                            let cap_r = egui::Rect::from_min_size(egui::pos2(crect.right() - 62.0, crect.center().y - 8.5), egui::vec2(56.0, 17.0));
                            ui.painter().rect_filled(cap_r, egui::Rounding::same(4.5), pal.surface_muted);
                            ui.painter().rect_stroke(cap_r, egui::Rounding::same(4.5), egui::Stroke::new(1.0_f32, pal.hairline));
                            ui.painter().text(cap_r.center(), egui::Align2::CENTER_CENTER, "Ctrl⇧P", FontId::monospace(10.0), pal.ink_subtle);
                        }
                        if cresp
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text("Bảng lệnh nhanh (Ctrl+Shift+P)")
                            .clicked()
                        {
                            self.cmd_open = !self.cmd_open;
                            self.cmd_query.clear();
                            self.cmd_idx = 0;
                            self.cmd_just_opened = self.cmd_open;
                        }
                        let end_x = ui.cursor().max.x;
                        right_used_w = (start_x - end_x).abs().max(260.0);
                    });
                    ctx.data_mut(|d| d.insert_temp(egui::Id::new("header-right-w"), right_used_w));
                });
            });

        // ---- HANG 2 (THANH CONG CU HOP NHAT): Tep + Xuat (Word/PDF/MD/HTML/In/Lo) + Dinh dang + Chen + Cong cu ----
        if !self.ribbon_open || self.zen_mode {
            return;
        }
        egui::TopBottomPanel::top("unified-toolbar")
            .frame(
                egui::Frame::default()
                    .fill(pal.chrome)
                    .stroke(egui::Stroke::new(1.0_f32, pal.hairline))
                    .inner_margin(egui::Margin::symmetric(10.0, 5.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(2.0, 3.0);

                    // Nhom 1: Tep (Menu tep + Luu + Gan day)
                    let mut file_act: u8 = 0;
                    icon_menu(ui, "folder-open", "Tệp (Mới, Mở, Mở thư mục, Lưu thành…)", 0.0, |ui| {
                        if ui.button("Tài liệu mới (Ctrl+N)").clicked() { file_act = 1; }
                        if ui.button("Mở file… (Ctrl+O)").clicked() { file_act = 2; }
                        if ui.button("Mở thư mục…").clicked() { file_act = 3; }
                        if ui.add_enabled(!self.closed.is_empty(), egui::Button::new("Mở lại tab đã đóng (Ctrl+Shift+T)")).clicked() { file_act = 4; }
                        ui.separator();
                        if ui.button("Lưu thành… (Ctrl+Shift+S)").clicked() { file_act = 5; }
                        if ui.button("Lưu tất cả tab").clicked() { file_act = 6; }
                        ui.separator();
                        if ui.button("Thoát ứng dụng").clicked() { file_act = 7; }
                    });
                    match file_act {
                        1 => self.new_doc(),
                        2 => self.open_dialog_files(),
                        3 => {
                            if let Some(d) = rfd::FileDialog::new().set_title("Chọn thư mục").pick_folder() {
                                self.open_path(&d);
                            }
                        }
                        4 => self.reopen_closed(),
                        5 => { self.save_doc(self.active, true); }
                        6 => {
                            let idxs: Vec<usize> = (0..self.docs.len()).filter(|&i| self.docs[i].dirty()).collect();
                            let n = idxs.len();
                            for i in idxs { self.save_doc(i, false); }
                            self.status = format!("Đã lưu {n} tab.");
                        }
                        7 => self.request_exit(ctx),
                        _ => {}
                    }
                    if ibtn(ui, "save", "Lưu (Ctrl+S)", 0.0, true, false).clicked() {
                        self.save_doc(self.active, false);
                    }
                    let recent = self.recent.clone();
                    let mut open_rec: Option<String> = None;
                    let mut clear_rec = false;
                    icon_menu(ui, "clock", &format!("Tệp mở gần đây ({})", recent.len()), 0.0, |ui| {
                        ui.set_min_width(280.0);
                        if recent.is_empty() {
                            ui.label("Chưa có tệp nào được mở gần đây.");
                        }
                        for p in &recent {
                            let exists = Path::new(p).exists();
                            let name = short_name(p, 38);
                            let r = ui.add(egui::Button::new(RichText::new(name).color(if exists { ui.visuals().text_color() } else { ui.visuals().weak_text_color() })).frame(false));
                            if r.on_hover_text(p).clicked() {
                                open_rec = Some(p.clone());
                            }
                        }
                        if !recent.is_empty() {
                            ui.separator();
                            if ui.button("Xoá danh sách gần đây").clicked() { clear_rec = true; }
                        }
                    });
                    if clear_rec { self.recent.clear(); self.persist_session(); }
                    if let Some(p) = open_rec { self.open_recent(&p); }

                    vsep(ui);

                    // Nhom 2: Cac nut Xuat tach biet ro rang, co vien nhe & hieu ung hover
                    let exp_fg = if dark { rgb(125, 211, 252) } else { rgb(3, 105, 161) };
                    let exp_bg = if dark { egui::Color32::from_rgba_unmultiplied(56, 189, 248, 22) } else { rgb(240, 247, 255) };
                    let exp_hov = if dark { egui::Color32::from_rgba_unmultiplied(56, 189, 248, 52) } else { rgb(219, 234, 254) };
                    let exp_bd = if dark { egui::Color32::from_rgba_unmultiplied(56, 189, 248, 60) } else { rgb(186, 216, 246) };
                    let exp_bd_hov = if dark { rgb(125, 211, 252) } else { rgb(3, 105, 161) };
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        if toolbar_chip(ui, "Word", "Tùy chọn & Xuất Word (.docx) — A4/Letter, Header/Footer, TOC, OMML", exp_fg, exp_bg, exp_hov, exp_bd, exp_bd_hov) {
                            self.export_docx();
                        }
                        if toolbar_chip(ui, "PDF", "Xuất PDF sạch (.pdf) trực tiếp qua Edge/Chrome headless", exp_fg, exp_bg, exp_hov, exp_bd, exp_bd_hov) {
                            self.export_pdf_direct(ctx);
                        }
                        if toolbar_chip(ui, "MD", "Xuất bản sao Markdown (.md)", exp_fg, exp_bg, exp_hov, exp_bd, exp_bd_hov) {
                            self.export_md();
                        }
                        if toolbar_chip(ui, "HTML", "Xuất HTML (.html) độc lập (Mục lục nổi, 3 giao diện, MathType/LaTeX)", exp_fg, exp_bg, exp_hov, exp_bd, exp_bd_hov) {
                            self.export_html();
                        }
                        if toolbar_chip(ui, "In", "In tài liệu (Ctrl+P)", exp_fg, exp_bg, exp_hov, exp_bd, exp_bd_hov) {
                            self.export_pdf(ctx);
                        }
                        if toolbar_chip(ui, "Lô…", "Xuất hàng loạt nhiều tab / cả thư mục", exp_fg, exp_bg, exp_hov, exp_bd, exp_bd_hov) {
                            if let Some(dir) = self.docs.get(self.active).and_then(|d| d.path.as_ref()).and_then(|p| p.parent()) {
                                self.batch_cfg.out_dir = dir.join("exports");
                            }
                            self.batch_report.clear();
                            self.batch_open = true;
                        }
                    });

                    vsep(ui);

                    // Nhom 2b: Hoan tac / Lam lai (Undo/Redo nhieu buoc)
                    let can_undo = self.docs.get(self.active).map_or(false, |d| !d.undo_stack.is_empty() || d.text != d.last_snap_text);
                    let can_redo = self.docs.get(self.active).map_or(false, |d| !d.redo_stack.is_empty());
                    if ui.add_enabled(can_undo, egui::Button::new(RichText::new("↶").size(14.5)).frame(false).min_size(egui::vec2(24.0, 24.0)))
                        .on_hover_text("Hoàn tác")
                        .clicked()
                    {
                        self.undo_active();
                    }
                    if ui.add_enabled(can_redo, egui::Button::new(RichText::new("↷").size(14.5)).frame(false).min_size(egui::vec2(24.0, 24.0)))
                        .on_hover_text("Làm lại")
                        .clicked()
                    {
                        self.redo_active();
                    }

                    vsep(ui);

                    // Nhom 3: Dinh dang (B, I, </>, H ▾, Danh sach, Trich dan)
                    let mut kind: Option<FmtKind> = None;
                    if ibtn(ui, "bold", "Đậm (Ctrl+B)", 0.0, true, false).clicked() { kind = Some(FmtKind::Bold); }
                    if ibtn(ui, "italic", "Nghiêng (Ctrl+I)", 0.0, true, false).clicked() { kind = Some(FmtKind::Italic); }
                    if ibtn(ui, "code", "Mã trong dòng", 0.0, true, false).clicked() { kind = Some(FmtKind::Code); }
                    icon_menu(ui, "heading", "Tiêu đề (H1–H3)", 0.0, |ui| {
                        if ui.button("Tiêu đề 1 (#)").clicked() { kind = Some(FmtKind::H1); }
                        if ui.button("Tiêu đề 2 (##)").clicked() { kind = Some(FmtKind::H2); }
                        if ui.button("Tiêu đề 3 (###)").clicked() { kind = Some(FmtKind::H3); }
                    });
                    if ibtn(ui, "list", "Danh sách chấm", 0.0, true, false).clicked() { kind = Some(FmtKind::Bullet); }
                    let mut ins_callout: Option<&'static str> = None;
                    icon_menu(ui, "quote", "Trích dẫn & Khối Callout (NOTE/TIP/WARNING…)", 0.0, |ui| {
                        if ui.button("Trích dẫn thường (>)").clicked() { kind = Some(FmtKind::Quote); }
                        ui.separator();
                        ui.label(RichText::new("Khối cảnh báo / Callout").small().color(ui.visuals().weak_text_color()));
                        if ui.button("ℹ Ghi chú (NOTE)").clicked() { ins_callout = Some("\n> [!NOTE]\n> ⟦Nội dung ghi chú⟧\n"); }
                        if ui.button("✓ Mẹo (TIP)").clicked() { ins_callout = Some("\n> [!TIP]\n> ⟦Nội dung mẹo hữu ích⟧\n"); }
                        if ui.button("◆ Quan trọng (IMPORTANT)").clicked() { ins_callout = Some("\n> [!IMPORTANT]\n> ⟦Thông tin quan trọng⟧\n"); }
                        if ui.button("▲ Cảnh báo (WARNING)").clicked() { ins_callout = Some("\n> [!WARNING]\n> ⟦Nội dung cảnh báo⟧\n"); }
                        if ui.button("⚠ Thận trọng (CAUTION)").clicked() { ins_callout = Some("\n> [!CAUTION]\n> ⟦Cảnh báo rủi ro cao⟧\n"); }
                    });
                    if let Some(c) = ins_callout { self.insert_snippet(c); }

                    vsep(ui);

                    // Nhom 4: Toan & Chen (mau nhan xanh la nhe + nut chuyen MathType <-> LaTeX)
                    let m_bg = if dark { egui::Color32::from_rgba_unmultiplied(52, 211, 153, 26) } else { egui::Color32::from_rgba_unmultiplied(4, 120, 87, 18) };
                    let m_fg = if dark { rgb(110, 231, 183) } else { rgb(4, 120, 87) };
                    let mut snippet: Option<String> = None;
                    let mut ins_act: u8 = 0;
                    let mut toggle_math = false;
                    let mut tbl_op: Option<crate::workspace::TableOp> = None;
                    let mut align_tbl_req = false;
                    egui::Frame::default()
                        .fill(m_bg)
                        .rounding(egui::Rounding::same(7.0))
                        .inner_margin(egui::Margin::symmetric(4.0, 1.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            icon_menu(ui, "table", "Chèn / Chỉnh sửa bảng", 0.0, |ui| {
                                ui.set_min_width(195.0);
                                if ui.button("Chèn bảng mẫu").clicked() { kind = Some(FmtKind::Table); }
                                ui.separator();
                                if ui.button("+ Thêm hàng phía dưới").clicked() { tbl_op = Some(crate::workspace::TableOp::AddRowBelow); }
                                if ui.button("− Xóa hàng hiện tại").clicked() { tbl_op = Some(crate::workspace::TableOp::DeleteRow); }
                                if ui.button("+ Thêm cột bên phải").clicked() { tbl_op = Some(crate::workspace::TableOp::AddColRight); }
                                if ui.button("− Xóa cột cuối").clicked() { tbl_op = Some(crate::workspace::TableOp::DeleteCol); }
                                ui.separator();
                                if ui.button("Căn chỉnh đẹp dấu |").clicked() { align_tbl_req = true; }
                            });
                            if ibtn_w(ui, "text:$x$", "Công thức trong dòng $…$", 0.0, true, false, 34.0).clicked() {
                                self.wrap_selection("$", "$", "x^2");
                            }
                            if ibtn_w(ui, "text:$$", "Công thức riêng dòng $$…$$", 0.0, true, false, 32.0).clicked() {
                                self.wrap_selection("\n$$\n", "\n$$\n", "E = mc^2");
                            }
                            icon_menu(ui, "sigma", "Mẫu công thức & Chèn thêm (Ảnh, Liên kết, Mục lục…)", 0.0, |ui| {
                                ui.set_min_width(220.0);
                                ui.label(RichText::new("Mẫu công thức").small().color(ui.visuals().weak_text_color()));
                                for (name, tpl) in MATH_TEMPLATES {
                                    if ui.button(*name).clicked() { snippet = Some((*tpl).to_string()); }
                                }
                                ui.separator();
                                if ui.button("Chèn liên kết (Ctrl+K)").clicked() { kind = Some(FmtKind::Link); }
                                if ui.button("Chọn ảnh từ máy…").clicked() { ins_act = 1; }
                                if ui.button("Chèn khối mã").clicked() { kind = Some(FmtKind::Fence); }
                                if ui.button("Chèn mục lục tự động").clicked() { ins_act = 2; }
                                if ui.button("Chèn ngày hôm nay").clicked() { ins_act = 3; }
                            });
                            icon_menu_keep(ui, "text:Ω", "Bảng ký hiệu Hy Lạp, Toán tử & Đơn vị kỹ thuật", 0.0, |ui| {
                                ui.set_min_width(276.0);
                                ui.horizontal(|ui| {
                                    for (ti, (tname, _)) in SYMBOLS.iter().enumerate() {
                                        if ui.selectable_label(self.sym_tab as usize == ti, *tname).clicked() {
                                            self.sym_tab = ti as u8;
                                        }
                                    }
                                });
                                ui.separator();
                                let (_, list) = SYMBOLS[self.sym_tab.min((SYMBOLS.len() - 1) as u8) as usize];
                                egui::Grid::new("sym-picker-grid").spacing([4.0, 4.0]).show(ui, |ui| {
                                    for (si, sym) in list.iter().enumerate() {
                                        if ui.add(egui::Button::new(*sym).min_size(egui::vec2(40.0, 26.0))).clicked() {
                                            snippet = Some((*sym).to_string());
                                        }
                                        if (si + 1) % 6 == 0 {
                                            ui.end_row();
                                        }
                                    }
                                });
                            });
                            let mlbl = if self.math_mode_latex { "LaTeX" } else { "MathType" };
                            let mcol = if self.math_mode_latex { AMBER } else { m_fg };
                            let m_base = content_fill(dark);
                            let m_hov = if self.math_mode_latex {
                                AMBER.gamma_multiply(if dark { 0.24 } else { 0.14 })
                            } else {
                                m_fg.gamma_multiply(if dark { 0.24 } else { 0.12 })
                            };
                            let m_bd = if self.math_mode_latex { AMBER } else { border_color(dark) };
                            if toolbar_chip(
                                ui,
                                mlbl,
                                "Chuyển hiển thị công thức: MathType (dựng đẹp) ⇄ LaTeX (mã gốc) cho tệp này (Alt+M)",
                                mcol,
                                m_base,
                                m_hov,
                                m_bd,
                                mcol,
                            ) {
                                toggle_math = true;
                            }
                            });
                        });
                    if let Some(op) = tbl_op {
                        self.ensure_editable();
                        if let Some(doc) = self.docs.get_mut(self.active) {
                            if let Some((nt, off)) = crate::workspace::edit_markdown_table(&doc.text, doc.cursor_char, op) {
                                doc.push_undo();
                                doc.text = nt;
                                doc.cursor_char = off;
                                doc.sel_start = off;
                                doc.sel_end = off;
                                doc.push_undo();
                                let id = doc.id;
                                self.find_goto = Some((id, off, off));
                                self.status = "Đã cập nhật bảng Markdown.".into();
                            } else {
                                self.status = "Hãy đặt con trỏ vào một dòng của bảng rồi thử lại.".into();
                            }
                        }
                    }
                    if align_tbl_req {
                        self.format_table();
                    }
                    if toggle_math {
                        self.set_math_mode_latex(!self.math_mode_latex);
                    }
                    if let Some(s) = snippet { self.insert_snippet(&s); }
                    match ins_act {
                        1 => self.insert_image_from_disk(),
                        2 => self.insert_toc(),
                        3 => { let d = docx_today(); self.insert_snippet(&d); }
                        _ => {}
                    }
                    if let Some(k) = kind {
                        self.ensure_editable();
                        self.fmt(k);
                    }

                    vsep(ui);

                    // Nhom 5: Tim kiem, Sua loi & Cong cu khac ▾
                    if ibtn(ui, "search", "Tìm / Thay thế (Ctrl+F)", 0.0, true, self.find_open).clicked() {
                        self.find_open = !self.find_open;
                    }
                    if ibtn(ui, "wand", "Sửa lỗi trình bày & font… (Ctrl+Shift+F)", 0.0, true, false).clicked() {
                        self.open_fixer();
                    }
                    let mut tool_act: u8 = 0;
                    icon_menu(ui, "grid", "Công cụ khác & Trợ giúp", 0.0, |ui| {
                        ui.set_min_width(210.0);
                        if ui.button("Sửa nhanh khuyến nghị").clicked() { tool_act = 1; }
                        if ui.add_enabled(self.fx_undo.is_some(), egui::Button::new("Hoàn tác lần sửa")).clicked() { tool_act = 2; }
                        if ui.button("Kiểm tra công thức…").clicked() { tool_act = 3; }
                        if ui.button("Căn chỉnh bảng").clicked() { tool_act = 4; }
                        if ui.button("Thống kê tài liệu…").clicked() { tool_act = 5; }
                        if ui.button(if self.autosave { "✓ Tự động lưu (30s): Đang BẬT" } else { "Tự động lưu (30s): Đang tắt" }).clicked() { tool_act = 6; }
                        ui.separator();
                        if ui.button("Phím tắt (F1)").clicked() { tool_act = 7; }
                        if ui.button("Cú pháp Markdown & LaTeX").clicked() { tool_act = 8; }
                        if ui.button("Giới thiệu").clicked() { tool_act = 9; }
                    });
                    match tool_act {
                        1 => self.quick_fix(),
                        2 => self.undo_fix(),
                        3 => self.run_formula_check(),
                        4 => self.format_table(),
                        5 => self.dialog = Some(Dialog::Stats),
                        6 => { self.autosave = !self.autosave; self.persist_session(); }
                        7 => self.dialog = Some(Dialog::Shortcuts),
                        8 => self.dialog = Some(Dialog::Syntax),
                        9 => self.dialog = Some(Dialog::About),
                        _ => {}
                    }
                });
            });
    }

    // ---------------------------------------------------------------- trang bat dau
    // ---------------------------------------------------------------- trang bat dau (v1.1.0 hien dai kieu Fragma-UI)
    pub fn ui_start_page(&mut self, ui: &mut egui::Ui, nav: Option<crate::NavAction>) {
        let dark = self.dark;
        let sepia = is_sepia();
        let pal = ui_tokens::palette(dark, sepia);
        let ac = accent(dark);
        let recent = self.recent.clone();
        let mut open: Option<String> = None;
        let mut act: u8 = 0;
        let sp_view_w = (ui.available_width() - 16.0).max(240.0);
        let card_w = (sp_view_w - 32.0).clamp(260.0, 680.0).min(sp_view_w);
        let pad_x = ((sp_view_w - card_w) / 2.0).max(6.0);
        let card_inner = (card_w - 64.0).max(200.0);
        let sp_scroll_id = ui.make_persistent_id("start-page-scroll");
        let mut sp_scroll = egui::ScrollArea::vertical()
            .id_salt("start-page-scroll")
            .auto_shrink([false, false]);
        if let Some(nav_act) = nav {
            let cur_y = egui::scroll_area::State::load(ui.ctx(), sp_scroll_id)
                .map(|s| s.offset.y)
                .unwrap_or(self.start_last_y);
            let view_h = ui.available_height().max(60.0);
            let target_y = crate::compute_scroll_target_y(nav_act, cur_y, self.start_scrollable_y, view_h, 48.0);
            sp_scroll = sp_scroll.scroll_offset(egui::Vec2::new(0.0, target_y));
        }
        let sp_out = sp_scroll.show(ui, |ui| {
            ui.set_width(sp_view_w);
            ui.set_max_width(sp_view_w);
            egui::Frame::default()
                .fill(pal.paper)
                .stroke(egui::Stroke::new(1.0_f32, pal.hairline))
                .shadow(ui_tokens::paper_shadow(dark, sepia))
                .rounding(egui::Rounding::same(16.0))
                .outer_margin(egui::Margin { left: pad_x, right: pad_x, top: 18.0, bottom: 24.0 })
                .inner_margin(egui::Margin::symmetric(28.0, 22.0))
                .show(ui, |ui| {
                    ui.set_width(card_inner);
                    ui.set_max_width(card_inner);
                    ui.vertical_centered(|ui| {
                        // Hero badge logo
                        let (logo_r, _) = ui.allocate_exact_size(egui::vec2(46.0, 46.0), egui::Sense::hover());
                        ui.painter().rect_filled(logo_r, egui::Rounding::same(13.0), ac);
                        ui.painter().text(
                            logo_r.center(),
                            egui::Align2::CENTER_CENTER,
                            "M",
                            FontId::new(24.0, egui::FontFamily::Name("InterSemiBold".into())),
                            ui_tokens::on_accent(dark),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new("Markdown Tabs")
                                .font(FontId::new(24.0, egui::FontFamily::Name("InterSemiBold".into())))
                                .color(pal.ink),
                        );
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new("Xem, soạn thảo và xuất tài liệu kỹ thuật — hỗ trợ công thức OMML & Word chuẩn.")
                                .size(13.0)
                                .color(pal.ink_muted),
                        );
                        ui.add_space(5.0);
                        ui_tokens::badge_pill(
                            ui,
                            &format!("v{VERSION}"),
                            ac,
                            ac.gamma_multiply(if dark { 0.18 } else { 0.10 }),
                            Some(ac.gamma_multiply(0.32)),
                        );
                        ui.add_space(16.0);
                    });

                    // 3 the thao tac nhanh (Quick-Action Cards)
                    let cols = if card_inner >= 480.0 { 3 } else { 1 };
                    let gap = 10.0;
                    let cw = ((card_inner - gap * (cols as f32 - 1.0)) / cols as f32).max(130.0);
                    let actions: &[(u8, &str, &str, &str, &str)] = &[
                        (1, "folder-open", "Mở tệp .md", "Chọn một hoặc nhiều tài liệu", "Ctrl+O"),
                        (2, "folder-open", "Mở thư mục", "Duyệt cây dự án & tìm xuyên tệp", "Sidebar"),
                        (3, "edit", "Viết tài liệu mới", "Mở khung Chia đôi soạn trực tiếp", "Ctrl+N"),
                    ];
                    let draw_action = |ui: &mut egui::Ui, id: u8, ic: &str, title: &str, sub: &str, kbd: &str, w: f32| -> bool {
                        let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 92.0), egui::Sense::click());
                        let ht = ui_tokens::smooth_hover(ui.ctx(), egui::Id::new(("welcome-card", id)), resp.hovered());
                        let bg = mix(pal.surface_muted, pal.elevated, ht);
                        let bd = mix(pal.hairline, ac, ht * 0.72);
                        let p = ui.painter();
                        p.rect_filled(rect, egui::Rounding::same(11.0), bg);
                        p.rect_stroke(rect, egui::Rounding::same(11.0), egui::Stroke::new(1.0_f32, bd));
                        let ic_bg = egui::Rect::from_min_size(rect.left_top() + egui::vec2(12.0, 12.0), egui::vec2(28.0, 28.0));
                        p.rect_filled(ic_bg, egui::Rounding::same(7.5), ac.gamma_multiply(if dark { 0.20 } else { 0.11 }));
                        icons::paint(p, egui::Rect::from_center_size(ic_bg.center(), egui::vec2(15.0, 15.0)), ic, ac);
                        p.text(
                            egui::pos2(rect.right() - 12.0, ic_bg.center().y),
                            egui::Align2::RIGHT_CENTER,
                            kbd,
                            FontId::monospace(10.0),
                            pal.ink_subtle,
                        );
                        p.text(
                            rect.left_top() + egui::vec2(12.0, 50.0),
                            egui::Align2::LEFT_TOP,
                            title,
                            FontId::new(13.2, egui::FontFamily::Name("InterSemiBold".into())),
                            pal.ink,
                        );
                        p.text(
                            rect.left_top() + egui::vec2(12.0, 70.0),
                            egui::Align2::LEFT_TOP,
                            sub,
                            FontId::new(11.3, egui::FontFamily::Proportional),
                            pal.ink_muted,
                        );
                        resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                    };
                    if cols == 3 {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            for (id, ic, t, s, k) in actions {
                                if draw_action(ui, *id, ic, t, s, k, cw) {
                                    act = *id;
                                }
                            }
                        });
                    } else {
                        for (id, ic, t, s, k) in actions {
                            if draw_action(ui, *id, ic, t, s, k, card_inner) {
                                act = *id;
                            }
                            ui.add_space(6.0);
                        }
                    }

                    ui.add_space(24.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("TỆP MỞ GẦN ĐÂY").size(10.8).strong().color(pal.ink_subtle));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(format!("{} tệp", recent.len())).font(FontId::monospace(10.5)).color(pal.ink_subtle));
                        });
                    });
                    ui.add_space(6.0);
                    egui::Frame::default()
                        .fill(pal.surface_muted)
                        .stroke(egui::Stroke::new(1.0_f32, pal.hairline))
                        .rounding(egui::Rounding::same(11.0))
                        .inner_margin(egui::Margin::symmetric(8.0, 6.0))
                        .show(ui, |ui| {
                            ui.set_min_width((card_inner - 18.0).max(160.0));
                            if recent.is_empty() {
                                ui.add_space(10.0);
                                ui.vertical_centered(|ui| {
                                    ui.label(
                                        RichText::new("Chưa có tệp nào. Kéo thả file .md vào cửa sổ để mở nhanh.")
                                            .size(12.5)
                                            .color(pal.ink_muted),
                                    );
                                });
                                ui.add_space(10.0);
                            } else {
                                for (ri, p) in recent.iter().take(8).enumerate() {
                                    let exists = Path::new(p).exists();
                                    let dir = Path::new(p).parent().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default();
                                    let (rr, rresp) = ui.allocate_exact_size(egui::vec2(ui.available_width().max(120.0), 34.0), egui::Sense::click());
                                    let ht = ui_tokens::smooth_hover(ui.ctx(), egui::Id::new(("rec-row", ri)), rresp.hovered() && exists);
                                    if ht > 0.01 {
                                        ui.painter().rect_filled(rr, 7.0, mix(Color32::TRANSPARENT, pal.elevated, ht));
                                    }
                                    let ic_r = egui::Rect::from_center_size(egui::pos2(rr.left() + 16.0, rr.center().y), egui::vec2(14.0, 14.0));
                                    icons::paint(ui.painter(), ic_r, "file", if exists { mix(pal.ink_subtle, ac, ht) } else { pal.ink_subtle.gamma_multiply(0.5) });
                                    ui.painter().text(
                                        egui::pos2(rr.left() + 30.0, rr.center().y - 5.5),
                                        egui::Align2::LEFT_CENTER,
                                        short_name(p, 42),
                                        FontId::new(12.8, egui::FontFamily::Name("InterSemiBold".into())),
                                        if exists { mix(pal.ink, ac, ht * 0.45) } else { pal.ink_subtle },
                                    );
                                    let sub_txt = if exists { dir } else { format!("(Không còn trên đĩa) {dir}") };
                                    ui.painter().text(
                                        egui::pos2(rr.left() + 30.0, rr.center().y + 8.0),
                                        egui::Align2::LEFT_CENTER,
                                        short_name(&sub_txt, 68),
                                        FontId::monospace(10.3),
                                        pal.ink_subtle,
                                    );
                                    if rresp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(p).clicked() {
                                        open = Some(p.clone());
                                    }
                                }
                            }
                        });

                    ui.add_space(18.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(8.0, 4.0);
                        ui_tokens::kbd_cap(ui, "Ctrl+Shift+P", dark, sepia);
                        ui.label(RichText::new("Bảng lệnh").size(11.5).color(pal.ink_subtle));
                        ui.add_space(6.0);
                        ui_tokens::kbd_cap(ui, "Alt+M", dark, sepia);
                        ui.label(RichText::new("MathType / LaTeX").size(11.5).color(pal.ink_subtle));
                        ui.add_space(6.0);
                        ui_tokens::kbd_cap(ui, "F1", dark, sepia);
                        ui.label(RichText::new("Phím tắt").size(11.5).color(pal.ink_subtle));
                    });
                });
        });
        self.start_last_y = sp_out.state.offset.y;
        self.start_scrollable_y = (sp_out.content_size.y - sp_out.inner_rect.height()).max(0.0);
        match act {
            1 => self.open_dialog_files(),
            2 => {
                if let Some(d) = rfd::FileDialog::new().set_title("Chọn thư mục").pick_folder() {
                    self.open_path(&d);
                }
            }
            3 => self.set_view_mode(ViewMode::Split),
            _ => {}
        }
        if let Some(p) = open {
            self.open_recent(&p);
        }
    }

    // ---------------------------------------------------------------- hop thoai
    pub fn ui_dialogs(&mut self, ctx: &egui::Context) {
        let Some(d) = self.dialog else { return };
        let mut open = true;
        match d {
            Dialog::Fixer => self.dlg_fixer(ctx, &mut open),
            Dialog::Formulas => self.dlg_formulas(ctx, &mut open),
            Dialog::Stats => self.dlg_stats(ctx, &mut open),
            Dialog::Shortcuts => self.dlg_text(ctx, &mut open, "Phím tắt", SHORTCUTS),
            Dialog::Syntax => self.dlg_text(ctx, &mut open, "Cú pháp Markdown & công thức được hỗ trợ", SYNTAX),
            Dialog::About => self.dlg_about(ctx, &mut open),
        }
        if !open && self.dialog == Some(d) {
            self.dialog = None;
        }
    }

    fn dlg_fixer(&mut self, ctx: &egui::Context, open: &mut bool) {
        let screen = ctx.screen_rect();
        let mut apply = false;
        let mut undo = false;
        let mut close = false;
        let mut changed = false;
        let mut opts = self.fx_opts.clone();
        egui::Window::new("Sửa lỗi trình bày, font chữ & công thức")
            .open(open)
            .collapsible(false)
            .resizable(true)
            .default_width((screen.width() * 0.8).clamp(360.0, 640.0))
            .default_height((screen.height() * 0.8).clamp(300.0, 620.0))
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                if !self.fx_hint.is_empty() {
                    ui.label(RichText::new(&self.fx_hint).color(AMBER));
                    ui.add_space(4.0);
                }
                egui::ScrollArea::vertical().auto_shrink([false, false]).max_height((ui.available_height() - 190.0).max(120.0)).show(ui, |ui| {
                    fn cb(ui: &mut egui::Ui, changed: &mut bool, v: &mut bool, label: &str, tip: &str) {
                        if ui.checkbox(v, label).on_hover_text(tip).changed() {
                            *changed = true;
                        }
                    }
                    ui.label(RichText::new("Font chữ & mã ký tự").strong().color(ui.visuals().text_color()));
                    cb(ui, &mut changed, &mut opts.mojibake, "Sửa chữ bị vỡ mã (vd. \"Viá»‡t\" → \"Việt\")", "UTF-8 bị đọc nhầm thành Windows-1252");
                    cb(ui, &mut changed, &mut opts.symbol_font, "Ký tự font Symbol/MathType (ô vuông, ký tự lạ) → Hy Lạp, ≤, ≥, ∑…", "Vùng riêng U+F0xx khi dán từ Word/MathType");
                    cb(ui, &mut changed, &mut opts.nfc, "Gộp dấu tiếng Việt dạng tổ hợp (NFC)", "Dấu bị tách rời khỏi chữ cái");
                    cb(ui, &mut changed, &mut opts.invisible, "Xoá ký tự vô hình / điều khiển", "Zero-width, BOM, điều khiển…");
                    cb(ui, &mut changed, &mut opts.spaces, "Khoảng trắng không ngắt, Tab, CRLF → chuẩn", "NBSP, khoảng trắng Unicode → dấu cách");
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Font tiếng Việt cũ:");
                        let before = opts.legacy;
                        ui.selectable_value(&mut opts.legacy, fixer::Legacy::None, "Không");
                        ui.selectable_value(&mut opts.legacy, fixer::Legacy::Tcvn3, "TCVN3 (.VnTime)");
                        ui.selectable_value(&mut opts.legacy, fixer::Legacy::Vni, "VNI");
                        if before != opts.legacy {
                            changed = true;
                        }
                    });
                    ui.add_space(6.0);
                    ui.label(RichText::new("Công thức").strong().color(ui.visuals().text_color()));
                    cb(ui, &mut changed, &mut opts.math_delims, "\\( … \\) và \\[ … \\] → $ … $ và $$ … $$", "Cú pháp LaTeX kiểu cũ");
                    cb(ui, &mut changed, &mut opts.math_trim, "Bỏ khoảng trắng thừa trong $ x $", "Nhiều trình xem không nhận $ x $");
                    cb(ui, &mut changed, &mut opts.bare_latex, "Dòng LaTeX trần (không có $) → khối $$ … $$", "Vd. dòng chỉ có \\frac{a}{b} = …");
                    cb(ui, &mut changed, &mut opts.currency, "Dấu $ tiền tệ ($5, $10) → \\$ (tránh bị hiểu là công thức)", "");
                    cb(ui, &mut changed, &mut opts.unicode_scripts, "Chỉ số Unicode (x², H₂O) → công thức $x^{2}$", "Mặc định tắt");
                    ui.add_space(6.0);
                    ui.label(RichText::new("Trình bày").strong().color(ui.visuals().text_color()));
                    cb(ui, &mut changed, &mut opts.trim, "Xoá khoảng trắng cuối dòng, dòng trống thừa", "");
                    cb(ui, &mut changed, &mut opts.heading_space, "Tiêu đề thiếu dấu cách sau # (#Tiêu đề → # Tiêu đề)", "");
                    cb(ui, &mut changed, &mut opts.bullets, "Ký hiệu danh sách •, ●, ▪, – → \"-\"", "Thường gặp khi dán từ Word/PDF");
                    cb(ui, &mut changed, &mut opts.table_fix, "Bảng: thêm dòng trống phía trước và dòng phân cách |---|", "Bảng thiếu sẽ không hiển thị");
                    cb(ui, &mut changed, &mut opts.punct_space, "Bỏ dấu cách thừa trước , ; ! ?", "Mặc định tắt");
                    cb(ui, &mut changed, &mut opts.quotes, "Dấu nháy cong “ ” ‘ ’ → nháy thẳng", "Mặc định tắt");
                });
                ui.separator();
                ui.label(RichText::new("Dự kiến sẽ sửa").strong().color(ui.visuals().text_color()));
                egui::ScrollArea::vertical().id_salt("fx-summary").max_height(96.0).auto_shrink([false, true]).show(ui, |ui| {
                    if self.fx_changes.is_empty() {
                        ui.label(RichText::new("Không phát hiện lỗi nào với các tuỳ chọn đã chọn.").color(ui.visuals().weak_text_color()));
                    }
                    for c in &self.fx_changes {
                        ui.label(format!("• {} — {} chỗ", c.label, c.count));
                    }
                });
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    if ui.add_enabled(!self.fx_changes.is_empty(), egui::Button::new(RichText::new("Áp dụng cho tài liệu").strong().color(Color32::WHITE)).fill(accent(self.dark))).clicked() {
                        apply = true;
                    }
                    if ui.add_enabled(self.fx_undo.is_some(), egui::Button::new("Hoàn tác lần sửa")).clicked() {
                        undo = true;
                    }
                    if ui.button("Chọn khuyến nghị").clicked() {
                        let legacy = opts.legacy;
                        opts = fixer::Opts::recommended();
                        opts.legacy = legacy;
                        changed = true;
                    }
                    if ui.button("Đóng").clicked() {
                        close = true;
                    }
                });
            });
        self.fx_opts = opts;
        if changed {
            self.fx_dirty = true;
        }
        if self.fx_dirty {
            if let Some(doc) = self.docs.get(self.active) {
                self.fx_changes = fixer::fix(&doc.text, &self.fx_opts).1;
            }
            self.fx_dirty = false;
        }
        if apply {
            let o = self.fx_opts.clone();
            self.apply_fixes(o);
            if let Some(doc) = self.docs.get(self.active) {
                self.fx_changes = fixer::fix(&doc.text, &self.fx_opts).1;
            }
        }
        if undo {
            self.undo_fix();
        }
        if close {
            *open = false;
        }
    }

    fn dlg_formulas(&mut self, ctx: &egui::Context, open: &mut bool) {
        let screen = ctx.screen_rect();
        let mut goto: Option<usize> = None;
        let mut rerun = false;
        let mut to_fixer = false;
        let result = self.fm_result.clone();
        egui::Window::new("Kiểm tra công thức")
            .open(open)
            .collapsible(false)
            .resizable(true)
            .default_width((screen.width() * 0.7).clamp(340.0, 560.0))
            .default_height((screen.height() * 0.6).clamp(240.0, 480.0))
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                match &result {
                    None => {
                        ui.label("Chưa quét.");
                    }
                    Some((total, issues)) => {
                        if issues.is_empty() {
                            ui.label(RichText::new(format!("Đã quét {total} công thức — không phát hiện lỗi.")).color(Color32::from_rgb(40, 160, 90)));
                        } else {
                            ui.label(RichText::new(format!("Đã quét {total} công thức — {} vấn đề. Bấm vào dòng để nhảy tới vị trí.", issues.len())).color(AMBER));
                        }
                        ui.add_space(4.0);
                        egui::ScrollArea::vertical().auto_shrink([false, false]).max_height(ui.available_height() - 40.0).show(ui, |ui| {
                            for it in issues {
                                let r = ui.add(egui::Label::new(RichText::new(format!("Dòng {}: {}", it.line, it.msg)).strong().color(ui.visuals().text_color())).sense(egui::Sense::click()));
                                if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                    goto = Some(it.line);
                                }
                                ui.label(RichText::new(format!("    {}", it.snippet)).font(FontId::monospace(12.0)).color(ui.visuals().weak_text_color()));
                                ui.add_space(3.0);
                            }
                        });
                    }
                }
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Quét lại").clicked() {
                        rerun = true;
                    }
                    if ui.button("Sửa lỗi tự động…").clicked() {
                        to_fixer = true;
                    }
                });
            });
        if let Some(l) = goto {
            self.goto_line(l);
        }
        if rerun {
            self.run_formula_check();
        }
        if to_fixer {
            self.open_fixer();
        }
    }

    fn dlg_stats(&mut self, ctx: &egui::Context, open: &mut bool) {
        let Some(doc) = self.docs.get(self.active) else { return };
        let mut st = Stats::default();
        count_blocks(&doc.ast, &mut st);
        let words = doc.text.split_whitespace().count();
        let chars = doc.text.chars().count();
        let chars_ns = doc.text.chars().filter(|c| !c.is_whitespace()).count();
        let lines = doc.text.split('\n').count();
        let (formulas, _) = fixer::check_formulas(&doc.text);
        let mins = (words as f32 / 200.0).ceil() as usize;
        egui::Window::new("Thống kê tài liệu")
            .open(open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                egui::Grid::new("stats-grid").num_columns(2).spacing([24.0, 5.0]).show(ui, |ui| {
                    let mut row = |a: &str, b: String| {
                        ui.label(a);
                        ui.label(RichText::new(b).strong().color(ui.visuals().text_color()));
                        ui.end_row();
                    };
                    row("Số từ", words.to_string());
                    row("Số ký tự (cả dấu cách)", chars.to_string());
                    row("Số ký tự (không dấu cách)", chars_ns.to_string());
                    row("Số dòng", lines.to_string());
                    row("Đoạn văn", st.paragraphs.to_string());
                    row("Tiêu đề (H1…H6)", st.headings.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(" / "));
                    row("Mục danh sách", st.list_items.to_string());
                    row("Bảng", st.tables.to_string());
                    row("Khối code", st.code_blocks.to_string());
                    row("Trích dẫn", st.quotes.to_string());
                    row("Liên kết", st.links.to_string());
                    row("Ảnh", st.images.to_string());
                    row("Công thức", formulas.to_string());
                    row("Thời gian đọc (ước tính)", format!("{} phút", mins.max(1)));
                });
            });
    }

    fn dlg_text(&mut self, ctx: &egui::Context, open: &mut bool, title: &str, body: &str) {
        let screen = ctx.screen_rect();
        egui::Window::new(title)
            .open(open)
            .collapsible(false)
            .resizable(true)
            .default_width((screen.width() * 0.7).clamp(320.0, 560.0))
            .default_height((screen.height() * 0.7).clamp(240.0, 560.0))
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    for line in body.lines() {
                        if let Some(h) = line.strip_prefix("# ") {
                            ui.add_space(6.0);
                            ui.label(RichText::new(h).strong().size(15.0).color(ui.visuals().text_color()));
                        } else if line.is_empty() {
                            ui.add_space(3.0);
                        } else {
                            ui.label(RichText::new(line).font(FontId::monospace(12.5)));
                        }
                    }
                });
            });
    }

    fn dlg_about(&mut self, ctx: &egui::Context, open: &mut bool) {
        egui::Window::new("Giới thiệu")
            .open(open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label(RichText::new("Markdown Tabs").size(20.0).strong().color(ui.visuals().text_color()));
                ui.label(format!("Phiên bản {VERSION}"));
                ui.add_space(6.0);
                ui.label("Trình xem & soạn thảo Markdown đa tab (Rust + egui).");
                ui.label("Công thức LaTeX, xuất Word (.docx) chuẩn OOXML, sửa lỗi font/MathType.");
                ui.add_space(6.0);
                ui.label(RichText::new("Bảng mã TCVN3/VNI: dữ liệu từ thư viện vietnamese-conversion (MIT).").small().color(ui.visuals().weak_text_color()));
            });
    }

    pub fn ui_command_palette(&mut self, ctx: &egui::Context) {
        if !self.cmd_open {
            return;
        }
        enum CmdAct {
            BuiltIn(&'static str),
            JumpHeading(usize),
            JumpLine(usize),
            SwitchTab(usize),
        }
        let mut open = self.cmd_open;
        let mut chosen: Option<CmdAct> = None;
        let q_raw = self.cmd_query.trim().to_string();
        let q = fold_vi(&q_raw);

        // Xay dung danh sach lenh / tieu de (@) / dong (:) / tab
        let mut entries: Vec<(String, &'static str, CmdAct)> = Vec::new();
        if let Some(hq) = q_raw.strip_prefix('@') {
            let hqf = fold_vi(hq.trim());
            if let Some(doc) = self.docs.get(self.active) {
                for e in &doc.toc {
                    if hqf.is_empty() || fold_vi(&e.title).contains(&hqf) {
                        let tag = match e.level { 1 => "H1", 2 => "H2", 3 => "H3", 4 => "H4", 5 => "H5", _ => "H6" };
                        entries.push((format!("Tiêu đề: {}", e.title), tag, CmdAct::JumpHeading(e.char_offset)));
                    }
                }
            }
        } else if let Some(lq) = q_raw.strip_prefix(':') {
            let ln = lq.trim().parse::<usize>().unwrap_or(1).max(1);
            entries.push((format!("Nhảy tới dòng {ln}"), "Enter", CmdAct::JumpLine(ln)));
        } else {
            let items: &[(&'static str, &'static str, &'static str, &'static str)] = &[
                ("math", "Chuyển hiển thị công thức: MathType ⇄ LaTeX", "mathtype latex cong thuc", "Alt+M"),
                ("word", "Xuất Word (.docx) — Tùy chọn…", "xuat word docx", ""),
                ("pdf", "Xuất PDF sạch (.pdf)", "xuat pdf", ""),
                ("batch", "Xuất hàng loạt nhiều tệp…", "xuat hang loat batch", ""),
                ("md", "Xuất Markdown (.md)", "xuat md markdown", ""),
                ("html", "Xuất HTML (.html) độc lập", "xuat html", ""),
                ("print", "In tài liệu", "in print", "Ctrl+P"),
                ("undo", "Hoàn tác", "hoan tac undo", ""),
                ("redo", "Làm lại", "lam lai redo", ""),
                ("fixer", "Sửa lỗi trình bày & font…", "sua loi font tcvn3 vni mathtype", "Ctrl+Shift+F"),
                ("light", "Giao diện: Sáng (Light)", "sang light theme", ""),
                ("sepia", "Giao diện: Giấy ấm (Sepia)", "giay am sepia doc diu mat", ""),
                ("dark", "Giao diện: Tối (Dark)", "toi dark theme", ""),
                ("w_compact", "Độ rộng trang: Gọn (760 px)", "rong gon compact", ""),
                ("w_comfort", "Độ rộng trang: Vừa (980 px)", "rong vua comfortable", ""),
                ("w_full", "Độ rộng trang: Rộng tự do", "rong full", ""),
                ("f_sans", "Font đọc: Inter (Hiện đại)", "font inter sans", ""),
                ("f_segoe", "Font đọc: Segoe UI", "font segoe", ""),
                ("f_serif", "Font đọc: Times New Roman", "font times serif", ""),
                ("zen", "Bật / Tắt chế độ Tập trung (Zen)", "zen tap trung toan man hinh", ""),
                ("wrap", "Bật / Tắt xuống dòng mềm (Soft Wrap)", "wrap xuong dong mem", ""),
                ("sync", "Bật / Tắt cuộn đồng bộ 2 chiều", "cuon dong bo sync scroll", ""),
                ("zin", "Phóng to nội dung", "phong to zoom in", "Ctrl++"),
                ("zout", "Thu nhỏ nội dung", "thu nho zoom out", "Ctrl+-"),
                ("z100", "Đặt lại thu phóng 100%", "zoom 100 mac dinh", "Ctrl+0"),
                ("preview", "Chế độ xem: Xem trước", "xem truoc preview", "Ctrl+2"),
                ("split", "Chế độ xem: Chia đôi", "chia doi split", "Ctrl+3"),
                ("edit", "Chế độ xem: Soạn thảo", "soan thao edit", "Ctrl+1"),
                ("reopen", "Mở lại tab đã đóng gần nhất", "mo lai tab da dong reopen", "Ctrl+Shift+T"),
                ("toc", "Hiện / Ẩn thanh Mục lục", "muc luc toc sidebar", ""),
                ("find", "Tìm & Thay thế", "tim thay the find replace", "Ctrl+F"),
            ];
            for (id, label, keys, kbd) in items {
                if q.is_empty() || fold_vi(label).contains(&q) || keys.contains(&q) {
                    entries.push(((*label).to_string(), *kbd, CmdAct::BuiltIn(*id)));
                }
            }
            if !q.is_empty() {
                for (i, d) in self.docs.iter().enumerate() {
                    let name = d.path.as_ref().and_then(|p| p.file_name()).map(|f| f.to_string_lossy().into_owned()).unwrap_or_else(|| "Tài liệu mới".into());
                    if fold_vi(&name).contains(&q) {
                        entries.push((format!("Chuyển tab: {name}"), "Tab", CmdAct::SwitchTab(i)));
                    }
                }
            }
        }

        if entries.is_empty() {
            self.cmd_idx = 0;
        } else if self.cmd_idx >= entries.len() {
            self.cmd_idx = entries.len() - 1;
        }

        let (k_down, k_up, k_enter) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::ArrowDown),
                i.key_pressed(egui::Key::ArrowUp),
                i.key_pressed(egui::Key::Enter),
            )
        });
        if k_down && !entries.is_empty() {
            self.cmd_idx = (self.cmd_idx + 1) % entries.len();
        }
        if k_up && !entries.is_empty() {
            self.cmd_idx = (self.cmd_idx + entries.len() - 1) % entries.len();
        }

        let dark = self.dark;
        let sepia = is_sepia();
        let pal = ui_tokens::palette(dark, sepia);
        let ac = accent(dark);
        let screen = ctx.screen_rect();
        // Lop nen mo phia sau Bang lenh nhanh (kieu Fragma-UI dialog backdrop)
        egui::Area::new(egui::Id::new("cmd-palette-backdrop"))
            .fixed_pos(screen.min)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                let (br, bresp) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
                ui.painter().rect_filled(br, 0.0, egui::Color32::from_rgba_unmultiplied(8, 11, 18, if dark { 145 } else { 78 }));
                if bresp.clicked() {
                    open = false;
                }
            });

        let just_opened = self.cmd_just_opened;
        self.cmd_just_opened = false;
        let sel_idx = self.cmd_idx;
        let mut picked_i: Option<usize> = None;
        let pal_w = 540.0_f32.min((screen.width() - 32.0).max(280.0));
        egui::Area::new(egui::Id::new("cmd-palette-card"))
            .anchor(egui::Align2::CENTER_TOP, [0.0, 72.0])
            .order(egui::Order::Tooltip)
            .show(ctx, |ui| {
                ui.set_max_width(pal_w);
                ui_tokens::card_frame(dark, sepia, 14.0, egui::Margin::same(0.0))
                    .shadow(ui_tokens::popover_shadow(dark, sepia))
                    .show(ui, |ui| {
                        ui.set_width(pal_w);
                        ui.set_max_width(pal_w);
                        egui::Frame::default()
                            .inner_margin(egui::Margin::symmetric(14.0, 12.0))
                            .show(ui, |ui| {
                                let inner_w = (pal_w - 28.0).max(200.0);
                                ui.set_width(inner_w);
                                ui.horizontal(|ui| {
                                    let (ir, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                                    icons::paint(ui.painter(), ir, "search", ac);
                                    let te = ui.add(
                                        egui::TextEdit::singleline(&mut self.cmd_query)
                                            .id(egui::Id::new("cmd-palette-input"))
                                            .frame(false)
                                            .font(FontId::new(14.0, egui::FontFamily::Proportional))
                                            .hint_text("Gõ lệnh không dấu · @ tiêu đề · : số dòng · tên tệp…")
                                            .desired_width((inner_w - 72.0).max(120.0)),
                                    );
                                    if just_opened {
                                        te.request_focus();
                                    }
                                    if te.changed() {
                                        self.cmd_idx = 0;
                                    }
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui_tokens::kbd_cap(ui, "Esc", dark, sepia);
                                    });
                                });
                            });
                        let r = ui.available_rect_before_wrap();
                        ui.painter().line_segment([egui::pos2(r.left(), r.top()), egui::pos2(r.left() + pal_w, r.top())], egui::Stroke::new(1.0_f32, pal.hairline));
                        egui::Frame::default()
                            .inner_margin(egui::Margin::symmetric(8.0, 8.0))
                            .show(ui, |ui| {
                                let list_w = (pal_w - 16.0).max(200.0);
                                ui.set_width(list_w);
                                egui::ScrollArea::vertical().max_height(310.0).show(ui, |ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    if entries.is_empty() {
                                        ui.add_space(12.0);
                                        ui.vertical_centered(|ui| {
                                            ui.label(RichText::new("Không tìm thấy lệnh phù hợp.").size(13.0).color(pal.ink_muted));
                                        });
                                        ui.add_space(12.0);
                                    }
                                    for (i, (label, kbd, _)) in entries.iter().enumerate() {
                                        let is_sel = i == sel_idx;
                                        let (row_r, resp) = ui.allocate_exact_size(egui::vec2((list_w - 14.0).max(180.0), 30.0), egui::Sense::click());
                                        let ht = ui_tokens::smooth_hover(ctx, egui::Id::new(("cmd-row-hov", i)), resp.hovered() && !is_sel);
                                        if is_sel {
                                            ui.painter().rect_filled(row_r, 8.0, ac.gamma_multiply(if dark { 0.22 } else { 0.11 }));
                                            ui.painter().rect_filled(
                                                egui::Rect::from_min_size(row_r.left_top() + egui::vec2(0.0, 5.0), egui::vec2(3.0, row_r.height() - 10.0)),
                                                1.5,
                                                ac,
                                            );
                                            resp.scroll_to_me(None);
                                        } else if ht > 0.01 {
                                            ui.painter().rect_filled(row_r, 8.0, pal.surface_muted.gamma_multiply(ht));
                                        }
                                        ui.painter().text(
                                            egui::pos2(row_r.left() + 12.0, row_r.center().y),
                                            egui::Align2::LEFT_CENTER,
                                            label,
                                            FontId::new(13.0, if is_sel { egui::FontFamily::Name("InterSemiBold".into()) } else { egui::FontFamily::Proportional }),
                                            if is_sel { pal.ink } else { pal.ink_muted },
                                        );
                                        if !kbd.is_empty() {
                                            let kfont = FontId::monospace(10.2);
                                            let kg = ui.painter().layout_no_wrap((*kbd).to_string(), kfont, pal.ink_subtle);
                                            let kr = egui::Rect::from_min_size(
                                                egui::pos2(row_r.right() - kg.size().x - 16.0, row_r.center().y - 9.0),
                                                egui::vec2(kg.size().x + 10.0, 18.0),
                                            );
                                            ui.painter().rect_filled(kr, 5.0, pal.surface_muted);
                                            ui.painter().rect_stroke(kr, 5.0, egui::Stroke::new(1.0_f32, pal.hairline));
                                            ui.painter().galley(egui::pos2(kr.center().x - kg.size().x / 2.0, kr.center().y - kg.size().y / 2.0), kg, pal.ink_subtle);
                                        }
                                        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                            picked_i = Some(i);
                                        }
                                    }
                                });
                            });
                        let r2 = ui.available_rect_before_wrap();
                        ui.painter().line_segment([egui::pos2(r2.left(), r2.top()), egui::pos2(r2.left() + pal_w, r2.top())], egui::Stroke::new(1.0_f32, pal.hairline));
                        egui::Frame::default()
                            .fill(pal.chrome)
                            .rounding(egui::Rounding { nw: 0.0, ne: 0.0, sw: 14.0, se: 14.0 })
                            .inner_margin(egui::Margin::symmetric(12.0, 7.0))
                            .show(ui, |ui| {
                                ui.set_width((pal_w - 24.0).max(200.0));
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    ui_tokens::kbd_cap(ui, "↑↓", dark, sepia);
                                    ui.label(RichText::new("Di chuyển").size(11.0).color(pal.ink_subtle));
                                    ui.add_space(4.0);
                                    ui_tokens::kbd_cap(ui, "Enter", dark, sepia);
                                    ui.label(RichText::new("Chạy").size(11.0).color(pal.ink_subtle));
                                    ui.add_space(4.0);
                                    ui.label(RichText::new("@ tiêu đề · : dòng").size(11.0).color(pal.ink_subtle));
                                });
                            });
                    });
            });
        if let Some(i) = picked_i {
            if let Some((_, _, act)) = entries.into_iter().nth(i) {
                chosen = Some(act);
            }
        } else if k_enter && !entries.is_empty() {
            if let Some((_, _, act)) = entries.into_iter().nth(self.cmd_idx) {
                chosen = Some(act);
            }
        }
        self.cmd_open = open;
        if let Some(act) = chosen {
            self.cmd_open = false;
            match act {
                CmdAct::JumpHeading(off) => {
                    if let Some(doc) = self.docs.get(self.active) {
                        let (doc_id, text) = (doc.id, doc.text.clone());
                        self.goto_char(ctx, doc_id, off, off, &text);
                        self.toc_goto = Some((doc_id, off));
                        self.active_toc_off = Some(off);
                        ctx.data_mut(|d| d.insert_temp(egui::Id::new("preview-scroll-target"), off));
                    }
                }
                CmdAct::JumpLine(ln) => self.goto_line(ln),
                CmdAct::SwitchTab(i) => {
                    self.switch_to_tab(i);
                    self.persist_session();
                }
                CmdAct::BuiltIn(id) => match id {
                    "math" => self.set_math_mode_latex(!self.math_mode_latex),
                    "word" => self.export_docx(),
                    "pdf" => self.export_pdf_direct(ctx),
                    "print" => self.export_pdf(ctx),
                    "batch" => {
                        self.batch_report.clear();
                        self.batch_open = true;
                    }
                    "md" => self.export_md(),
                    "html" => self.export_html(),
                    "undo" => self.undo_active(),
                    "redo" => self.redo_active(),
                    "fixer" => self.open_fixer(),
                    "light" => self.set_theme_mode_app(ctx, 0),
                    "sepia" => self.set_theme_mode_app(ctx, 1),
                    "dark" => self.set_theme_mode_app(ctx, 2),
                    "w_compact" => { self.page_width = "compact".into(); self.persist_session(); }
                    "w_comfort" => { self.page_width = "comfortable".into(); self.persist_session(); }
                    "w_full" => { self.page_width = "full".into(); self.persist_session(); }
                    "f_sans" => { self.reading_font = "sans".into(); self.persist_session(); }
                    "f_segoe" => { self.reading_font = "segoe".into(); self.persist_session(); }
                    "f_serif" => { self.reading_font = "serif".into(); self.persist_session(); }
                    "zen" => self.zen_mode = !self.zen_mode,
                    "wrap" => {
                        self.word_wrap = !self.word_wrap;
                        self.persist_session();
                    }
                    "sync" => {
                        self.sync_scroll = !self.sync_scroll;
                        self.persist_session();
                    }
                    "zin" => { let z = self.zoom + 0.1; self.set_zoom(ctx, z); }
                    "zout" => { let z = self.zoom - 0.1; self.set_zoom(ctx, z); }
                    "z100" => self.set_zoom(ctx, 1.0),
                    "preview" => self.set_view_mode(ViewMode::Preview),
                    "split" => self.set_view_mode(ViewMode::Split),
                    "edit" => self.set_view_mode(ViewMode::Edit),
                    "reopen" => self.reopen_closed(),
                    "toc" => {
                        self.show_toc = !self.show_toc;
                        self.persist_session();
                    }
                    "find" => self.find_open = !self.find_open,
                    _ => {}
                },
            }
        }
    }
    // ---- v1.0.0: Hop thoai Tuy chon xuat Word (.docx) & Xuat hang loat ----
    pub fn ui_export_dialogs(&mut self, ctx: &egui::Context) {
        if self.docx_dlg_open {
            let mut open = self.docx_dlg_open;
            let mut do_export = false;
            let mut cancel = false;
            let dark = self.dark;
            let sepia = is_sepia();
            let pal = ui_tokens::palette(dark, sepia);
            let ac = accent(dark);
            egui::Window::new("Tùy chọn xuất Word (.docx)")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(530.0)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(RichText::new("MẪU NHANH").size(10.5).strong().color(pal.ink_subtle));
                    ui.add_space(3.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        if ui_tokens::ghost_pill_btn(ui, "Báo cáo kỹ thuật VN", "Khổ A4, lề đóng quyển, Times New Roman, có TOC & đánh số", false, ac, dark, sepia).clicked() {
                            let h = self.docx_opts.header_text.clone();
                            let f = self.docx_opts.footer_text.clone();
                            self.docx_opts = docx::DocxOpts::report_vn();
                            self.docx_opts.header_text = h;
                            self.docx_opts.footer_text = f;
                        }
                        if ui_tokens::ghost_pill_btn(ui, "Bản gọn đọc nhanh", "Lề chuẩn, giãn dòng thoáng, không TOC", false, ac, dark, sepia).clicked() {
                            self.docx_opts = docx::DocxOpts::compact_preset();
                        }
                    });
                    ui.add_space(10.0);
                    egui::Frame::default()
                        .fill(pal.surface_muted)
                        .stroke(egui::Stroke::new(1.0_f32, pal.hairline))
                        .rounding(egui::Rounding::same(10.0))
                        .inner_margin(egui::Margin::same(12.0))
                        .show(ui, |ui| {
                            egui::Grid::new("docx-opts-grid").num_columns(2).spacing([18.0, 9.0]).show(ui, |ui| {
                                ui.label(RichText::new("Khổ giấy").color(pal.ink_muted));
                                ui.horizontal(|ui| {
                                    ui.selectable_value(&mut self.docx_opts.paper, "A4".into(), "A4");
                                    ui.selectable_value(&mut self.docx_opts.paper, "Letter".into(), "Letter");
                                    ui.separator();
                                    ui.selectable_value(&mut self.docx_opts.landscape, false, "Dọc");
                                    ui.selectable_value(&mut self.docx_opts.landscape, true, "Ngang");
                                });
                                ui.end_row();

                                ui.label(RichText::new("Font chính").color(pal.ink_muted));
                                ui.horizontal(|ui| {
                                    for f in ["Times New Roman", "Arial", "Segoe UI", "Calibri"] {
                                        ui.selectable_value(&mut self.docx_opts.font, f.into(), f);
                                    }
                                });
                                ui.end_row();

                                ui.label(RichText::new("Cỡ chữ thân").color(pal.ink_muted));
                                ui.horizontal(|ui| {
                                    for sz in [10u16, 11, 12, 13] {
                                        ui.selectable_value(&mut self.docx_opts.font_pt, sz, format!("{sz} pt"));
                                    }
                                });
                                ui.end_row();

                                ui.label(RichText::new("Giãn dòng").color(pal.ink_muted));
                                ui.horizontal(|ui| {
                                    for (m, lbl) in [(100u16, "1.0"), (115, "1.15"), (130, "1.3"), (150, "1.5")] {
                                        ui.selectable_value(&mut self.docx_opts.line_mult, m, lbl);
                                    }
                                });
                                ui.end_row();

                                ui.label(RichText::new("Lề trang").color(pal.ink_muted));
                                ui.horizontal(|ui| {
                                    ui.selectable_value(&mut self.docx_opts.margin, "binding".into(), "Đóng quyển (T 3·P 2 cm)");
                                    ui.selectable_value(&mut self.docx_opts.margin, "standard".into(), "Chuẩn (2 cm)");
                                    ui.selectable_value(&mut self.docx_opts.margin, "narrow".into(), "Hẹp (1.27 cm)");
                                });
                                ui.end_row();

                                ui.label(RichText::new("Đầu trang").color(pal.ink_muted));
                                ui.add(egui::TextEdit::singleline(&mut self.docx_opts.header_text).hint_text("(Để trống nếu không dùng)").desired_width(300.0));
                                ui.end_row();

                                ui.label(RichText::new("Chân trang").color(pal.ink_muted));
                                ui.add(egui::TextEdit::singleline(&mut self.docx_opts.footer_text).hint_text("Vd: Tài liệu nội bộ").desired_width(300.0));
                                ui.end_row();
                            });
                        });
                    ui.add_space(10.0);
                    ui.label(RichText::new("CẤU TRÚC TÀI LIỆU").size(10.5).strong().color(pal.ink_subtle));
                    ui.add_space(4.0);
                    ui.checkbox(&mut self.docx_opts.auto_number, "Tự động đánh số đề mục (1., 1.1., 1.1.1.)");
                    ui.checkbox(&mut self.docx_opts.insert_toc, "Chèn Mục lục tự động (cập nhật được trong Word bằng Update Field)");
                    ui.checkbox(&mut self.docx_opts.page_numbers, "Đánh số trang ở chân trang (Trang X / Y)");
                    ui.add_space(6.0);
                    ui.label(RichText::new("Công thức xuất dạng OMML Equation (chỉnh sửa được trong Word); Callout giữ nguyên khung màu.").size(11.5).color(pal.ink_subtle));
                    ui_tokens::soft_rule(ui, pal.hairline, 8.0);
                    ui.horizontal(|ui| {
                        if ui_tokens::primary_btn(ui, "Xuất file .docx…", ac, dark).clicked() {
                            do_export = true;
                        }
                        if ui.button("Hủy").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            cancel = true;
                        }
                    });
                });
            if cancel {
                open = false;
            }
            self.docx_dlg_open = open;
            if do_export {
                self.docx_dlg_open = false;
                self.run_export_docx_now();
            }
        }

        if self.batch_open {
            let mut open = self.batch_open;
            let mut run_now = false;
            let mut pick_out = false;
            let mut open_out = false;
            let mut close_btn = false;
            let dark = self.dark;
            let sepia = is_sepia();
            let pal = ui_tokens::palette(dark, sepia);
            let ac = accent(dark);
            egui::Window::new("Xuất hàng loạt nhiều tệp")
                .open(&mut open)
                .collapsible(false)
                .resizable(true)
                .default_width(520.0)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    egui::Frame::default()
                        .fill(pal.surface_muted)
                        .stroke(egui::Stroke::new(1.0_f32, pal.hairline))
                        .rounding(egui::Rounding::same(10.0))
                        .inner_margin(egui::Margin::same(12.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Nguồn:").color(pal.ink_muted));
                                ui.selectable_value(&mut self.batch_cfg.from_folder, false, format!("Các tab đang mở ({})", self.docs.len()));
                                ui.selectable_value(&mut self.batch_cfg.from_folder, true, "Cả thư mục hiện tại");
                            });
                            if self.batch_cfg.from_folder {
                                ui.add_space(4.0);
                                ui.checkbox(&mut self.batch_cfg.include_subfolders, "Bao gồm thư mục con");
                            }
                            ui_tokens::soft_rule(ui, pal.hairline, 6.0);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Định dạng:").color(pal.ink_muted));
                                ui.checkbox(&mut self.batch_cfg.out_docx, "Word (.docx)");
                                ui.checkbox(&mut self.batch_cfg.out_html, "HTML (.html)");
                                ui.checkbox(&mut self.batch_cfg.out_pdf, "PDF sạch (.pdf)");
                            });
                            ui_tokens::soft_rule(ui, pal.hairline, 6.0);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Thư mục lưu:").color(pal.ink_muted));
                                ui.add(egui::Label::new(RichText::new(self.batch_cfg.out_dir.display().to_string()).font(FontId::monospace(11.2)).color(pal.ink)).truncate());
                                if ui.button("Chọn…").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() { pick_out = true; }
                            });
                        });
                    if !self.batch_report.is_empty() {
                        ui.add_space(8.0);
                        ui.label(RichText::new("KẾT QUẢ").size(10.5).strong().color(pal.ink_subtle));
                        ui.add_space(3.0);
                        egui::Frame::default()
                            .fill(pal.code_bg)
                            .stroke(egui::Stroke::new(1.0_f32, pal.hairline))
                            .rounding(egui::Rounding::same(8.0))
                            .inner_margin(egui::Margin::same(8.0))
                            .show(ui, |ui| {
                                egui::ScrollArea::vertical().max_height(150.0).show(ui, |ui| {
                                    for line in &self.batch_report {
                                        ui.label(RichText::new(line).font(FontId::monospace(11.5)).color(pal.ink_muted));
                                    }
                                });
                            });
                    }
                    ui_tokens::soft_rule(ui, pal.hairline, 8.0);
                    ui.horizontal(|ui| {
                        let can_run = self.batch_cfg.out_docx || self.batch_cfg.out_html || self.batch_cfg.out_pdf;
                        if ui.add_enabled_ui(can_run, |ui| ui_tokens::primary_btn(ui, "Bắt đầu xuất", ac, dark)).inner.clicked() {
                            run_now = true;
                        }
                        if ui.button("Mở thư mục kết quả").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() { open_out = true; }
                        if ui.button("Đóng").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() { close_btn = true; }
                    });
                });
            if close_btn { open = false; }
            self.batch_open = open;
            if pick_out {
                if let Some(d) = rfd::FileDialog::new().set_title("Chọn thư mục lưu kết quả").pick_folder() {
                    self.batch_cfg.out_dir = d;
                }
            }
            if open_out {
                let _ = std::fs::create_dir_all(&self.batch_cfg.out_dir);
                crate::workspace::reveal_in_explorer(&self.batch_cfg.out_dir.join("."));
            }
            if run_now {
                self.run_batch_export();
            }
        }
    }

    fn run_batch_export(&mut self) {
        let out_dir = self.batch_cfg.out_dir.clone();
        if let Err(e) = std::fs::create_dir_all(&out_dir) {
            self.batch_report = vec![format!("Lỗi tạo thư mục đầu ra: {e}")];
            return;
        }
        let mut jobs: Vec<(String, String, PathBuf)> = Vec::new();
        if self.batch_cfg.from_folder {
            let Some(root) = self.docs.get(self.active).and_then(|d| d.path.as_ref()).and_then(|p| p.parent()).map(|x| x.to_path_buf()) else {
                self.batch_report = vec!["Hãy mở một tệp trên đĩa trước khi chọn xuất cả thư mục.".into()];
                return;
            };
            let mut files = Vec::new();
            crate::export::collect_folder_md(&root, self.batch_cfg.include_subfolders, &mut files);
            for p in files {
                if let Ok(raw) = std::fs::read(&p) {
                    let (txt, _) = crate::decode_bytes(&raw);
                    let stem = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "tai-lieu".into());
                    let dir = p.parent().map(|x| x.to_path_buf()).unwrap_or_else(|| PathBuf::from("."));
                    jobs.push((stem, txt, dir));
                }
            }
        } else {
            for (i, d) in self.docs.iter().enumerate() {
                let stem = d.path.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| format!("tai-lieu-{}", i + 1));
                let dir = d.path.as_ref().and_then(|p| p.parent()).map(|x| x.to_path_buf()).unwrap_or_else(|| PathBuf::from("."));
                jobs.push((stem, d.text.clone(), dir));
            }
        }
        let mut ok = 0usize;
        let mut err = 0usize;
        let mut report = Vec::new();
        for (stem, text, dir) in jobs {
            if self.batch_cfg.out_docx {
                let ast = crate::parse_markdown(&text);
                match docx::build_with_opts(&ast, &dir, &stem, VERSION, &self.docx_opts)
                    .and_then(|bytes| std::fs::write(out_dir.join(format!("{stem}.docx")), bytes).ok())
                {
                    Some(()) => { ok += 1; report.push(format!("✓ {stem}.docx")); }
                    None => { err += 1; report.push(format!("× {stem}.docx (lỗi ghi)")); }
                }
            }
            if self.batch_cfg.out_html {
                let html = html_from_markdown_rich(&text, &stem, false, &dir, "light", true);
                match std::fs::write(out_dir.join(format!("{stem}.html")), html) {
                    Ok(()) => { ok += 1; report.push(format!("✓ {stem}.html")); }
                    Err(e) => { err += 1; report.push(format!("× {stem}.html ({e})")); }
                }
            }
            if self.batch_cfg.out_pdf {
                let html = html_from_markdown_rich(&text, &stem, false, &dir, "light", false);
                match crate::export::export_clean_pdf(&html, &out_dir.join(format!("{stem}.pdf"))) {
                    Ok(()) => { ok += 1; report.push(format!("✓ {stem}.pdf")); }
                    Err(e) => { err += 1; report.push(format!("× {stem}.pdf ({e})")); }
                }
            }
        }
        report.insert(0, format!("Hoàn tất: {ok} tệp thành công, {err} lỗi."));
        self.status = format!("Xuất hàng loạt: {ok} thành công, {err} lỗi.");
        self.batch_report = report;
    }
}

/// Bo dau tieng Viet phuc vu tim kiem nhanh khong dau trong Bang lenh nhanh.
pub fn fold_vi(s: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    s.to_lowercase()
        .nfd()
        .filter(|c| !('\u{0300}'..='\u{036f}').contains(c))
        .map(|c| match c {
            'đ' | 'Đ' => 'd',
            x => x,
        })
        .collect()
}


/// Markdown -> HTML day du (cong thuc = MathML, in duoc, tuong thich v0.5-v0.9).
pub fn html_from_markdown(text: &str, title: &str, auto_print: bool, doc_dir: &Path) -> String {
    html_from_markdown_rich(text, title, auto_print, doc_dir, "light", !auto_print)
}

/// Markdown -> HTML doc lap nang cao v1.0.0:
/// Muc luc noi ben trai, 3 theme (Sang/Giay am/Toi), nut chuyen MathType/LaTeX, nut Sao chep ma.
pub fn html_from_markdown_rich(
    text: &str,
    title: &str,
    auto_print: bool,
    doc_dir: &Path,
    init_theme: &str,
    interactive_chrome: bool,
) -> String {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_TASKLISTS);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_FOOTNOTES);
    opts.insert(Options::ENABLE_MATH);
    // Sua loi B2: thoat dau $ tien te truoc khi parse HTML / PDF giong khung Xem truoc
    let safe_text = crate::escape_currency_for_parse(text);
    let mut in_code_lang: Option<String> = None;
    let mut code_buf = String::new();
    let mut toc_items: Vec<(u8, String, String)> = Vec::new();
    let mut in_head_lvl: Option<u8> = None;
    let mut head_buf = String::new();
    let mut raw_evs: Vec<Event> = Vec::new();
    for ev in Parser::new_ext(&safe_text, opts) {
        match ev {
            Event::Start(Tag::Heading { level, .. }) => {
                let lv = match level {
                    HeadingLevel::H1 => 1, HeadingLevel::H2 => 2, HeadingLevel::H3 => 3,
                    HeadingLevel::H4 => 4, HeadingLevel::H5 => 5, HeadingLevel::H6 => 6,
                };
                in_head_lvl = Some(lv);
                head_buf.clear();
                raw_evs.push(ev);
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some(lv) = in_head_lvl.take() {
                    let t = head_buf.trim().to_string();
                    if lv <= 3 && !t.is_empty() {
                        let id = slugify(&t);
                        toc_items.push((lv, t, id));
                    }
                }
                raw_evs.push(ev);
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                let lang = match kind {
                    pulldown_cmark::CodeBlockKind::Fenced(l) => l.to_string(),
                    _ => String::new(),
                };
                in_code_lang = Some(lang);
                code_buf.clear();
            }
            Event::End(TagEnd::CodeBlock) => {
                let lang = in_code_lang.take().unwrap_or_default();
                let hl = crate::syntax::highlight_to_html(&code_buf, &lang);
                let cls = if lang.is_empty() { String::new() } else { format!(" class=\"language-{}\"", docx::xml_escape(&lang)) };
                let lang_lbl = if lang.is_empty() { "CODE".to_string() } else { docx::xml_escape(&lang.to_uppercase()) };
                let head = if interactive_chrome {
                    format!("<div class=\"code-head\"><span>{lang_lbl}</span><button type=\"button\" class=\"copy-btn\" onclick=\"copyCode(this)\">Sao chép</button></div>")
                } else {
                    String::new()
                };
                raw_evs.push(Event::Html(format!("<div class=\"code-box\">{head}<pre><code{cls}>{hl}</code></pre></div>\n").into()));
                code_buf.clear();
            }
            Event::Text(t) if in_code_lang.is_some() => {
                code_buf.push_str(&t);
            }
            Event::InlineMath(t) => {
                if in_head_lvl.is_some() { head_buf.push_str(&t); }
                let mml = math::to_mathml(&t, false);
                let raw = docx::xml_escape(&format!("${t}$"));
                raw_evs.push(Event::Html(format!("<span class=\"mwrap\"><span class=\"mm-view\">{mml}</span><code class=\"mm-raw\">{raw}</code></span>").into()));
            }
            Event::DisplayMath(t) => {
                let mml = math::to_mathml(&t, true);
                let raw = docx::xml_escape(&format!("$$\n{t}\n$$"));
                raw_evs.push(Event::Html(format!("<div class=\"mwrap mdisp\"><div class=\"mm-view\">{mml}</div><pre class=\"mm-raw\">{raw}</pre></div>").into()));
            }
            Event::Start(Tag::Image { link_type, dest_url, title, id }) => {
                let nd = crate::media::embed_data_uri(&dest_url, doc_dir).map(pulldown_cmark::CowStr::from).unwrap_or(dest_url);
                raw_evs.push(Event::Start(Tag::Image { link_type, dest_url: nd, title, id }));
            }
            Event::Html(h) => raw_evs.push(Event::Html(crate::media::embed_html_img_src(&h, doc_dir).into())),
            Event::InlineHtml(h) => raw_evs.push(Event::InlineHtml(crate::media::embed_html_img_src(&h, doc_dir).into())),
            e => {
                if in_head_lvl.is_some() {
                    if let Event::Text(ref t) | Event::Code(ref t) = e {
                        head_buf.push_str(t);
                    }
                }
                raw_evs.push(e);
            }
        }
    }
    let mut body = String::new();
    pulldown_cmark::html::push_html(&mut body, raw_evs.into_iter());
    // Gan id neo cho h1..h3 de muc luc noi nhay dung vi tri
    for (_, _, id) in &toc_items {
        for tag in ["<h1>", "<h2>", "<h3>"] {
            if let Some(pos) = body.find(tag) {
                let repl = format!("<{} id=\"{}\">", &tag[1..3], docx::xml_escape(id));
                body.replace_range(pos..pos + tag.len(), &repl);
                break;
            }
        }
    }
    for (marker, kind) in [
        ("[!NOTE]", crate::workspace::CalloutKind::Note),
        ("[!TIP]", crate::workspace::CalloutKind::Tip),
        ("[!IMPORTANT]", crate::workspace::CalloutKind::Important),
        ("[!WARNING]", crate::workspace::CalloutKind::Warning),
        ("[!CAUTION]", crate::workspace::CalloutKind::Caution),
    ] {
        let needle = format!("<blockquote>\n<p>{marker}");
        if body.contains(&needle) {
            let rep = format!(
                "<blockquote class=\"callout {}\"><p class=\"callout-title\">{} {}</p><p>",
                kind.css_class(),
                kind.icon(),
                kind.label()
            );
            body = body.replace(&needle, &rep);
        }
    }
    let body = body.replace("<table", "<div class=\"tw\"><table").replace("</table>", "</table></div>");
    let toc_html = if interactive_chrome && !toc_items.is_empty() {
        let mut s = String::from("<aside class=\"toc\"><div class=\"toc-head\">Mục lục</div>");
        for (lv, t, id) in &toc_items {
            let pad = (lv.saturating_sub(1)) * 12;
            s.push_str(&format!(
                "<a class=\"toc-l{lv}\" style=\"padding-left:{}px\" href=\"#{}\">{}</a>",
                8 + pad,
                docx::xml_escape(id),
                docx::xml_escape(t)
            ));
        }
        s.push_str("</aside>");
        s
    } else {
        String::new()
    };
    let bar_html = if interactive_chrome {
        "<div class=\"topbar\"><span class=\"brand\">Markdown Tabs</span>\
         <div class=\"tbtns\">\
         <button type=\"button\" onclick=\"toggleMath(this)\" id=\"btnMath\">MathType</button>\
         <button type=\"button\" onclick=\"cycleTheme(this)\" id=\"btnTheme\">Giao diện</button>\
         <button type=\"button\" onclick=\"window.print()\">In / PDF</button>\
         </div></div>".to_string()
    } else {
        String::new()
    };
    let script = if auto_print {
        "<script>window.addEventListener('load',function(){setTimeout(function(){window.print()},500)})</script>".to_string()
    } else if interactive_chrome {
        "<script>\
         function copyCode(b){var c=b.closest('.code-box').querySelector('code').innerText;navigator.clipboard&&navigator.clipboard.writeText(c);var o=b.innerText;b.innerText='Đã chép';setTimeout(function(){b.innerText=o},1400);}\
         function toggleMath(b){var r=document.documentElement;var l=r.getAttribute('data-math')==='latex';r.setAttribute('data-math',l?'mathtype':'latex');b.innerText=l?'MathType':'LaTeX';}\
         function cycleTheme(){var r=document.documentElement;var t=r.getAttribute('data-theme');var n=t==='light'?'sepia':t==='sepia'?'dark':'light';r.setAttribute('data-theme',n);}\
         </script>".to_string()
    } else {
        String::new()
    };
    let safe_theme = match init_theme { "sepia" => "sepia", "dark" => "dark", _ => "light" };
    let css = ":root{--bg:#f3f6fa;--paper:#fff;--ink:#1f2328;--muted:#57606a;--bd:#d8dee4;--code:#f6f8fa;--acc:#2563eb;--th:#e9f0fb;--alt:#f7f9fc}\
html[data-theme=sepia]{--bg:#e9e0cd;--paper:#faf4e6;--ink:#3b2e1e;--muted:#7a664d;--bd:#d4c5aa;--code:#f1e9d6;--acc:#b45309;--th:#ede3cc;--alt:#f4ecda}\
html[data-theme=dark]{--bg:#0e131d;--paper:#172030;--ink:#e6edf3;--muted:#94a3b8;--bd:#263246;--code:#0d1117;--acc:#60a5fa;--th:#1e293b;--alt:#1b2537}\
*{box-sizing:border-box}body{margin:0;font-family:'Segoe UI',Arial,sans-serif;background:var(--bg);color:var(--ink);line-height:1.65}\
.topbar{position:sticky;top:0;z-index:20;display:flex;align-items:center;justify-content:space-between;padding:8px 18px;background:var(--paper);border-bottom:1px solid var(--bd)}\
.brand{font-weight:700;color:var(--acc)}.tbtns{display:flex;gap:8px}\
.tbtns button,.copy-btn{border:1px solid var(--bd);background:var(--code);color:var(--ink);border-radius:6px;padding:4px 10px;font-size:12px;cursor:pointer}\
.layout{display:flex;max-width:1280px;margin:0 auto;padding:18px;gap:18px;align-items:flex-start}\
.toc{position:sticky;top:58px;width:240px;flex:0 0 240px;background:var(--paper);border:1px solid var(--bd);border-radius:10px;padding:12px;max-height:calc(100vh - 80px);overflow-y:auto}\
.toc-head{font-weight:700;font-size:12px;text-transform:uppercase;color:var(--muted);margin-bottom:8px;letter-spacing:.04em}\
.toc a{display:block;color:var(--ink);text-decoration:none;font-size:13px;padding:3px 6px;border-radius:5px}.toc a:hover{background:var(--code);color:var(--acc)}.toc-l1{font-weight:600}\
main{flex:1;min-width:0;background:var(--paper);border:1px solid var(--bd);border-radius:12px;padding:28px 36px;max-width:940px;margin:0 auto}\
h1,h2{border-bottom:1px solid var(--bd);padding-bottom:.3em}\
.tw{overflow-x:auto;margin:0 0 1em}table{border-collapse:collapse;width:100%}th,td{border:1px solid var(--bd);padding:6px 12px;vertical-align:top}th{background:var(--th);font-weight:600}tbody tr:nth-child(even) td{background:var(--alt)}\
code{background:var(--code);padding:1px 4px;border-radius:4px}\
.code-box{border:1px solid var(--bd);border-radius:8px;overflow:hidden;margin:12px 0;background:var(--code)}\
.code-head{display:flex;justify-content:space-between;align-items:center;padding:5px 10px;border-bottom:1px solid var(--bd);font-size:11px;color:var(--muted);font-weight:600}\
pre{background:var(--code);padding:12px;overflow-x:auto;margin:0;line-height:1.5}pre code{background:none;padding:0}\
.tok-kw{color:#cf222e;font-weight:600}.tok-str{color:#0a3069}.tok-num{color:#0550ae}.tok-cmt{color:#6e7781;font-style:italic}.tok-ty{color:#8250df}.tok-acc{color:#953800}\
html[data-theme=dark] .tok-kw{color:#ff7b72}html[data-theme=dark] .tok-str{color:#a5d6ff}html[data-theme=dark] .tok-num{color:#79c0ff}html[data-theme=dark] .tok-ty{color:#d2a8ff}\
blockquote{border-left:4px solid #e8930c;margin-left:0;padding:4px 14px;color:var(--muted)}\
.callout{border-radius:0 8px 8px 0;padding:10px 14px;margin:12px 0;color:var(--ink)}.callout-title{font-weight:700;margin:0 0 4px}\
.callout-note{border-left-color:#2563eb;background:rgba(37,99,235,.08)}.callout-note .callout-title{color:#2563eb}\
.callout-tip{border-left-color:#059669;background:rgba(5,150,105,.08)}.callout-tip .callout-title{color:#059669}\
.callout-important{border-left-color:#7c3aed;background:rgba(124,58,237,.08)}.callout-important .callout-title{color:#7c3aed}\
.callout-warning{border-left-color:#d97706;background:rgba(217,119,6,.1)}.callout-warning .callout-title{color:#b45309}\
.callout-caution{border-left-color:#dc2626;background:rgba(220,38,38,.09)}.callout-caution .callout-title{color:#dc2626}\
img{max-width:100%;height:auto}math{font-size:1.15em}math[display=block]{margin:.9em 0}\
.mm-raw{display:none;font-family:Consolas,monospace;color:#047857}html[data-math=latex] .mm-view{display:none}html[data-math=latex] .mm-raw{display:inline}html[data-math=latex] .mdisp .mm-raw{display:block}\
@media(max-width:900px){.toc{display:none}.layout{padding:10px}main{padding:18px}}\
@media print{.topbar,.toc,.copy-btn{display:none!important}body{background:#fff;color:#000}.layout{display:block;padding:0;margin:0;max-width:none}main{border:none;padding:0;max-width:none}pre{white-space:pre-wrap}*{-webkit-print-color-adjust:exact;print-color-adjust:exact}tr,img,pre,blockquote,math[display=block]{break-inside:avoid}thead{display:table-header-group}h1,h2,h3{break-after:avoid}.tw{overflow:visible}}";
    format!(
        "<!DOCTYPE html><html lang='vi' data-theme='{safe_theme}' data-math='mathtype'><head><meta charset='utf-8'><meta name='viewport' content='width=device-width,initial-scale=1'><title>{}</title><style>{css}</style></head><body>{bar_html}<div class='layout'>{toc_html}<main>{body}</main></div>{script}</body></html>",
        docx::xml_escape(title)
    )
}

#[cfg(test)]
mod html_tests {
    use super::*;

    #[test]
    fn html_has_mathml() {
        let h = html_from_markdown("Cho $x^2$ và\n\n$$\\frac{a}{b}$$\n", "T", false, Path::new("."));
        assert!(h.contains("<math"), "{h}");
        assert!(h.contains("<mfrac>"), "{h}");
    }

    /// MDT_HTML_IN -> MDT_HTML_OUT de kiem tra bang trinh duyet that
    #[test]
    fn html_sample_file() {
        let (Ok(i), Ok(o)) = (std::env::var("MDT_HTML_IN"), std::env::var("MDT_HTML_OUT")) else { return };
        let t = std::fs::read_to_string(&i).unwrap();
        let dir = Path::new(&i).parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from("."));
        std::fs::write(o, html_from_markdown(&t, "Mau", false, &dir)).unwrap();
    }

    #[test]
    fn html_embeds_local_image_and_table_align() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
        let md = "![Logo](icon-256.png)\n\n| a | b |\n|:--|--:|\n| 1 | 2 |\n";
        let h = html_from_markdown(md, "T", false, &dir);
        assert!(h.contains("src=\"data:image/png;base64,"), "anh phai duoc nhung: {}", &h[..h.len().min(400)]);
        assert!(h.contains("text-align: right"), "can le cot phai duoc giu");
        assert!(h.contains("<div class=\"tw\"><table"));
    }

    #[test]
    fn html_export_preserves_currency_dollars() {
        let md = "Chi phi $0,777/m va $8,5/thang, cong thuc that $x^2 + y^2$.\n";
        let h = html_from_markdown(md, "T", false, Path::new("."));
        assert!(h.contains("$0,777/m") && h.contains("$8,5/thang"), "mat dau $ tien te trong HTML: {h}");
        assert_eq!(h.matches("<math").count(), 1, "chi cong thuc that moi duoc render MathML: {h}");
    }

    #[test]
    fn html_export_renders_callout_and_syntax() {
        let md = "> [!WARNING]\n> Kiem tra an mon.\n\n```python\ndef f(x):\n    return x\n```\n";
        let h = html_from_markdown(md, "T", false, Path::new("."));
        assert!(h.contains("callout-warning"), "{h}");
        assert!(h.contains("tok-kw\">def"), "{h}");
    }

    #[test]
    fn html_v100_has_toc_theme_and_math_toggle() {
        let md = "# Muc mot\n\nDoan van $x^2$.\n\n## Muc con\n\n```sql\nSELECT 1;\n```\n";
        let h = html_from_markdown_rich(md, "T", false, Path::new("."), "sepia", true);
        assert!(h.contains("data-theme='sepia'"), "phai co theme sepia");
        assert!(h.contains("class=\"toc\""), "phai co muc luc noi");
        assert!(h.contains("toggleMath"), "phai co nut chuyen MathType/LaTeX");
        assert!(h.contains("copyCode"), "phai co nut sao chep ma");
    }
}

fn docx_today() -> String {
    // ngay UTC dang dd/mm/yyyy (khong them phu thuoc chrono)
    let secs = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) as i64;
    let z = secs.div_euclid(86400) + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{d:02}/{m:02}/{y}")
}

const SHORTCUTS: &str = "# Tệp
Ctrl+N          Tài liệu mới
Ctrl+O          Mở file
Ctrl+S          Lưu
Ctrl+Shift+S    Lưu thành
Ctrl+W          Đóng tab
Ctrl+Shift+T    Mở lại tab đã đóng
Ctrl+P          In / Lưu PDF
Ctrl+Shift+P    Bảng lệnh nhanh (@ tiêu đề, : số dòng)
Alt+M           Chuyển công thức MathType ⇄ LaTeX
Ctrl+V          Dán ảnh (lưu assets/) hoặc dán bảng Excel → Markdown
Tab / Shift+Tab Thụt / giảm thụt lề danh sách & dòng chọn
# Soạn thảo
Ctrl+B          Đậm
Ctrl+I          Nghiêng
Ctrl+K          Chèn liên kết
Ctrl+F          Tìm kiếm
Ctrl+H          Thay thế
Ctrl+Shift+F    Sửa lỗi trình bày / font / công thức
# Xem
Ctrl+1          Chỉ soạn thảo
Ctrl+2          Chỉ xem trước
Ctrl+3          Chia đôi
Ctrl++ / Ctrl+- Phóng to / thu nhỏ
Ctrl+0          Đặt lại 100%
F11             Toàn màn hình
F1              Bảng phím tắt này
Esc             Đóng hộp thoại
# Điều hướng
Home / End      Đầu / cuối file (Xem trước) · Đầu / cuối dòng (Soạn thảo)
Ctrl+Home / End Đi lên đầu file / xuống tận cùng (Soạn thảo)
PageUp / PgDn   Cuộn lên / xuống 1 trang
Shift+PageUp    Đi lên đầu file
Shift+PageDown  Xuống tận cùng file";

const SYNTAX: &str = "# Markdown
# Tiêu đề, **đậm**, *nghiêng*, ~~gạch~~, `code`
- danh sách, 1. danh sách số, - [x] việc đã xong
> trích dẫn, --- đường kẻ, | bảng | với | dòng phân cách |
[liên kết](url), ![ảnh](duong-dan.png), [^1] chú thích
# Công thức
Trong dòng: $x^2 + y^2 = z^2$     Riêng dòng: $$ ... $$
\\frac{a}{b}  \\sqrt{x}  \\sqrt[n]{x}  x^{2}  x_{i}  x_i^2
\\sum_{i=1}^{n}  \\prod  \\int_a^b  \\lim_{x \\to 0}  \\oint  \\iint
\\left( ... \\right)  \\left[ ... \\right|  \\left\\{ ... \\right.
\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix}   pmatrix bmatrix vmatrix
\\begin{cases} ... \\end{cases}   \\begin{aligned} ... \\end{aligned}
\\vec{v} \\hat{x} \\bar{x} \\dot{x} \\ddot{x} \\tilde{x} \\overline{AB} \\underline{x}
\\overbrace{...}^{n}  \\underbrace{...}_{n}  \\overset{a}{=}  \\xrightarrow{f}
\\mathbb{R}  \\mathbf{x}  \\mathrm{d}  \\text{văn bản}  \\operatorname{tên}
\\alpha \\beta \\gamma \\delta \\theta \\lambda \\mu \\pi \\sigma \\omega \\Delta \\Sigma \\Omega
\\le \\ge \\ne \\approx \\equiv \\propto \\in \\notin \\subset \\cup \\cap
\\to \\Rightarrow \\Leftrightarrow \\mapsto \\infty \\partial \\nabla \\pm \\times \\cdot \\div
\\sin \\cos \\tan \\log \\ln \\exp \\lim \\max \\min \\det
Khoảng cách: \\, \\: \\; \\quad \\qquad
# Xuất Word
Công thức được xuất thành Equation (OMML) của Word — bấm vào để sửa trong Word.";


#[cfg(test)]
mod helper_tests {
    use super::*;

    #[test]
    fn slug_and_decode() {
        assert_eq!(slugify("Phần 6: Kết luận!"), "phần-6-kết-luận");
        assert_eq!(percent_decode("ph%E1%BA%A7n-6"), "phần-6");
    }

    #[test]
    fn table_alignment() {
        let l: Vec<String> = ["| a | bbb |", "|---|:-:|", "| long cell | x |"].iter().map(|s| s.to_string()).collect();
        let r = align_table_lines(&l);
        assert_eq!(r[0], "| a         | bbb |");
        assert_eq!(r[1], "| --------- | :-: |");
        assert_eq!(r[2], "| long cell |  x  |");
        // chay lai khong doi
        assert_eq!(align_table_lines(&r), r);
    }

    #[test]
    fn plain_text_export() {
        let ast = crate::parse_markdown("# T\n\nMột đoạn **đậm** và $x^2$.\n\n- a\n- b\n");
        let mut out = String::new();
        ast_to_text(&ast, &mut out, 0);
        assert!(out.contains("T\n\nMột đoạn đậm và x^2."), "{out}");
        assert!(out.contains("- a\n- b"), "{out}");
    }

    #[test]
    fn fold_vi_strips_diacritics_and_d_stroke() {
        assert_eq!(fold_vi("Đánh giá ăn mòn & Chuyển đổi"), "danh gia an mon & chuyen doi");
        assert_eq!(fold_vi("Giấy ấm (Sepia)"), "giay am (sepia)");
    }
}
