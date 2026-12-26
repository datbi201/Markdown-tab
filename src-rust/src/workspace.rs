//! Tien ich v0.9.0: Callout/Alerts, dan anh/Excel, chinh sua bang,
//! soan thao thong minh, cay thu muc da cap, tim xuyen thu muc, tick task.

use crate::Block;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

// ================================================================= Callouts
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalloutKind {
    Note,
    Tip,
    Important,
    Warning,
    Caution,
}

impl CalloutKind {
    pub fn from_marker(name: &str) -> Option<Self> {
        match name.trim().to_ascii_uppercase().as_str() {
            "NOTE" => Some(CalloutKind::Note),
            "TIP" => Some(CalloutKind::Tip),
            "IMPORTANT" => Some(CalloutKind::Important),
            "WARNING" => Some(CalloutKind::Warning),
            "CAUTION" => Some(CalloutKind::Caution),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CalloutKind::Note => "Ghi chú (NOTE)",
            CalloutKind::Tip => "Mẹo (TIP)",
            CalloutKind::Important => "Quan trọng (IMPORTANT)",
            CalloutKind::Warning => "Cảnh báo (WARNING)",
            CalloutKind::Caution => "Thận trọng (CAUTION)",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            CalloutKind::Note => "ℹ",
            CalloutKind::Tip => "✓",
            CalloutKind::Important => "◆",
            CalloutKind::Warning => "▲",
            CalloutKind::Caution => "⚠",
        }
    }

    pub fn css_class(self) -> &'static str {
        match self {
            CalloutKind::Note => "callout-note",
            CalloutKind::Tip => "callout-tip",
            CalloutKind::Important => "callout-important",
            CalloutKind::Warning => "callout-warning",
            CalloutKind::Caution => "callout-caution",
        }
    }

    /// Mau hex cho DOCX (bar, fill)
    pub fn docx_colors(self) -> (&'static str, &'static str) {
        match self {
            CalloutKind::Note => ("2563EB", "EFF6FF"),
            CalloutKind::Tip => ("059669", "ECFDF5"),
            CalloutKind::Important => ("7C3AED", "F5F3FF"),
            CalloutKind::Warning => ("D97706", "FFFBEB"),
            CalloutKind::Caution => ("DC2626", "FEF2F2"),
        }
    }
}

/// Phat hien `[!NOTE]` / `[!TIP]` / `[!IMPORTANT]` / `[!WARNING]` / `[!CAUTION]` o dau trich dan.
/// Tra ve `(kind, body_blocks_da_cat_marker)`.
pub fn split_callout_blocks(blocks: &[Block]) -> Option<(CalloutKind, Vec<Block>)> {
    let Some(Block::Paragraph(first_sp)) = blocks.first() else { return None };
    let mut joined = String::new();
    for s in first_sp {
        if s.link.is_some() || s.image.is_some() || s.math.is_some() || s.code || s.strong || s.em || s.strike {
            break;
        }
        joined.push_str(&s.text);
        if joined.contains(']') || joined.len() > 32 {
            break;
        }
    }
    let lead = joined.len() - joined.trim_start().len();
    let trimmed = &joined[lead..];
    if !trimmed.starts_with("[!") {
        return None;
    }
    let close = trimmed.find(']')?;
    let kind = CalloutKind::from_marker(&trimmed[2..close])?;
    let mut to_strip = lead + close + 1;
    let mut out = blocks.to_vec();
    if let Some(Block::Paragraph(sp)) = out.first_mut() {
        while to_strip > 0 && !sp.is_empty() {
            let slen = sp[0].text.len();
            if slen <= to_strip {
                to_strip -= slen;
                sp.remove(0);
            } else {
                sp[0].text = sp[0].text[to_strip..].to_string();
                to_strip = 0;
            }
        }
        if let Some(first) = sp.first_mut() {
            first.text = first.text.trim_start_matches([' ', '\t', '\r', '\n']).to_string();
            if first.text.is_empty() {
                sp.remove(0);
            }
        }
        if sp.is_empty() {
            out.remove(0);
        }
    }
    Some((kind, out))
}

// =========================================================== Clipboard helpers
/// Chuyen du lieu bang dang TSV (sao chep tu Excel / Word) thanh bang Markdown chuan.
/// Tra ve `None` neu khong phai bang nhieu dong / nhieu cot co tab.
pub fn tsv_to_markdown_table(text: &str) -> Option<String> {
    let norm = text.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = norm.split('\n').filter(|l| !l.trim().is_empty()).collect();
    if lines.len() < 2 || !lines.iter().all(|l| l.contains('\t')) {
        return None;
    }
    let rows: Vec<Vec<String>> = lines
        .iter()
        .map(|l| l.split('\t').map(|c| c.trim().replace('|', "\\|")).collect())
        .collect();
    let ncols = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    if ncols < 2 {
        return None;
    }
    let mut out = String::new();
    for (ri, r) in rows.iter().enumerate() {
        out.push('|');
        for c in 0..ncols {
            let cell = r.get(c).map(|s| s.as_str()).unwrap_or("");
            out.push(' ');
            out.push_str(cell);
            out.push_str(" |");
        }
        out.push('\n');
        if ri == 0 {
            out.push('|');
            for _ in 0..ncols {
                out.push_str(" --- |");
            }
            out.push('\n');
        }
    }
    Some(out)
}

/// Luu anh RGBA tu clipboard thanh PNG trong thu muc `assets/` canh file Markdown.
/// Tra ve `(duong_dan_day_du, duong_dan_markdown_tuong_doi)`.
pub fn save_clipboard_png(
    doc_dir: Option<&Path>,
    stem: &str,
    width: usize,
    height: usize,
    rgba: &[u8],
) -> Result<(PathBuf, String), String> {
    if width == 0 || height == 0 || rgba.len() < width * height * 4 {
        return Err("Dữ liệu ảnh clipboard không hợp lệ.".into());
    }
    let base_dir = match doc_dir {
        Some(d) => d.join("assets"),
        None => std::env::temp_dir().join("MarkdownTabs").join("assets"),
    };
    std::fs::create_dir_all(&base_dir).map_err(|e| format!("Không tạo được thư mục assets: {e}"))?;
    let safe_stem: String = stem
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .take(32)
        .collect();
    let safe_stem = if safe_stem.is_empty() { "anh".to_string() } else { safe_stem };
    let ts = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let mut name = format!("{safe_stem}_{ts}.png");
    let mut full = base_dir.join(&name);
    let mut k = 1u32;
    while full.exists() {
        name = format!("{safe_stem}_{ts}_{k}.png");
        full = base_dir.join(&name);
        k += 1;
    }
    let img = image::RgbaImage::from_raw(width as u32, height as u32, rgba[..width * height * 4].to_vec())
        .ok_or_else(|| "Không dựng được ảnh PNG.".to_string())?;
    img.save(&full).map_err(|e| format!("Không ghi được file ảnh: {e}"))?;
    let md_path = if doc_dir.is_some() {
        format!("assets/{name}")
    } else {
        full.to_string_lossy().replace('\\', "/").replace(' ', "%20")
    };
    Ok((full, md_path))
}

// =========================================================== Task toggle
/// Dao trang thai `[ ]` <-> `[x]` cua o cong viec thu `task_idx` (0-based) trong nguon Markdown.
pub fn toggle_nth_task_checkbox(text: &str, task_idx: usize) -> Option<String> {
    let mut in_fence = false;
    let mut seen = 0usize;
    let mut byte_off = 0usize;
    for line in text.split_inclusive('\n') {
        let trim = line.trim_start();
        if trim.starts_with("```") || trim.starts_with("~~~") {
            in_fence = !in_fence;
            byte_off += line.len();
            continue;
        }
        if !in_fence {
            let lead = line.len() - trim.len();
            let marker_len = if trim.starts_with("- [ ] ") || trim.starts_with("* [ ] ") || trim.starts_with("+ [ ] ")
                || trim.starts_with("- [x] ") || trim.starts_with("- [X] ")
                || trim.starts_with("* [x] ") || trim.starts_with("* [X] ")
                || trim.starts_with("+ [x] ") || trim.starts_with("+ [X] ")
            {
                Some(3usize) // offset toi ky tu ben trong [...]
            } else {
                // Ho tro danh sach so: `1. [ ] `
                let digits = trim.bytes().take_while(|b| b.is_ascii_digit()).count();
                if digits > 0 && trim.len() >= digits + 6 && trim[digits..].starts_with(". [") {
                    let c = trim.as_bytes()[digits + 3];
                    if matches!(c, b' ' | b'x' | b'X') && trim.as_bytes().get(digits + 4) == Some(&b']') {
                        Some(digits + 3)
                    } else {
                        None
                    }
                } else {
                    None
                }
            };
            if let Some(rel_idx) = marker_len {
                if seen == task_idx {
                    let pos = byte_off + lead + rel_idx;
                    let mut out = text.to_string();
                    let cur = out.as_bytes()[pos];
                    let next = if cur == b' ' { 'x' } else { ' ' };
                    out.replace_range(pos..pos + 1, &next.to_string());
                    return Some(out);
                }
                seen += 1;
            }
        }
        byte_off += line.len();
    }
    None
}

// =========================================================== Smart editor
/// Xu ly tu tiep noi danh sach khi nhan Enter.
/// Tra ve: `Some(true, "")` neu dong chi co ky hieu rong (thoat danh sach),
/// `Some(false, prefix)` neu can chen them prefix tiep theo.
pub fn smart_enter_continuation(line_before_cursor: &str) -> Option<(bool, String)> {
    let lead_len = line_before_cursor.len() - line_before_cursor.trim_start().len();
    let indent = &line_before_cursor[..lead_len];
    let trim = &line_before_cursor[lead_len..];
    // Task list
    for prefix in ["- [ ] ", "- [x] ", "- [X] ", "* [ ] ", "* [x] ", "* [X] "] {
        if let Some(rest) = trim.strip_prefix(prefix) {
            if rest.trim().is_empty() {
                return Some((true, String::new()));
            }
            return Some((false, format!("\n{indent}- [ ] ")));
        }
    }
    // Bullet list
    for prefix in ["- ", "* ", "+ "] {
        if let Some(rest) = trim.strip_prefix(prefix) {
            if rest.trim().is_empty() {
                return Some((true, String::new()));
            }
            return Some((false, format!("\n{indent}{prefix}")));
        }
    }
    // Ordered list: `1. `
    let digits = trim.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits > 0 && trim[digits..].starts_with(". ") {
        let rest = &trim[digits + 2..];
        if rest.trim().is_empty() {
            return Some((true, String::new()));
        }
        let n: usize = trim[..digits].parse().unwrap_or(1);
        return Some((false, format!("\n{indent}{}. ", n + 1)));
    }
    None
}

/// Thut le / giam thut le 2 dau cach cho cac dong nam trong `[a..b]` (char index).
pub fn indent_char_range(text: &str, a: usize, b: usize, outdent: bool) -> (String, usize, usize) {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut off = 0usize;
    let mut first_line = 0usize;
    let mut last_line = 0usize;
    for (i, l) in lines.iter().enumerate() {
        let end = off + l.chars().count();
        if a >= off && a <= end {
            first_line = i;
        }
        if b >= off && b <= end {
            last_line = i;
        }
        off = end + 1;
    }
    if last_line < first_line {
        last_line = first_line;
    }
    let mut out_lines = Vec::with_capacity(lines.len());
    let mut new_a = a;
    let mut new_b = b;
    for (i, l) in lines.iter().enumerate() {
        if i >= first_line && i <= last_line {
            if outdent {
                let removed = if l.starts_with("  ") {
                    2
                } else if l.starts_with('\t') || l.starts_with(' ') {
                    1
                } else {
                    0
                };
                out_lines.push(l.chars().skip(removed).collect::<String>());
                if i == first_line {
                    new_a = new_a.saturating_sub(removed);
                }
                new_b = new_b.saturating_sub(removed);
            } else {
                out_lines.push(format!("  {l}"));
                if i == first_line {
                    new_a += 2;
                }
                new_b += 2;
            }
        } else {
            out_lines.push((*l).to_string());
        }
    }
    (out_lines.join("\n"), new_a, new_b)
}

/// Tim cong thuc `$...$` hoac `$$...$$` ma con tro dang nam ben trong (de xem thu nhanh).
pub fn find_math_at_cursor(text: &str, cursor_char: usize) -> Option<(String, bool)> {
    let cs: Vec<char> = text.chars().collect();
    let n = cs.len();
    let cur = cursor_char.min(n);
    // Quet display $$...$$
    let mut i = 0usize;
    while i + 1 < n {
        if cs[i] == '$' && cs[i + 1] == '$' {
            let start = i + 2;
            if let Some(j) = (start..n.saturating_sub(1)).find(|&k| cs[k] == '$' && cs[k + 1] == '$') {
                if cur >= i && cur <= j + 2 {
                    let src: String = cs[start..j].iter().collect();
                    if !src.trim().is_empty() {
                        return Some((src.trim().to_string(), true));
                    }
                }
                i = j + 2;
                continue;
            }
        }
        i += 1;
    }
    // Quet inline $...$ tren cung dong
    let line_start = (0..cur).rev().find(|&k| cs[k] == '\n').map(|k| k + 1).unwrap_or(0);
    let line_end = (cur..n).find(|&k| cs[k] == '\n').unwrap_or(n);
    let mut i = line_start;
    while i < line_end {
        if cs[i] == '$' && (i == 0 || cs[i - 1] != '\\') && cs.get(i + 1) != Some(&'$') {
            if let Some(j) = (i + 1..line_end).find(|&k| cs[k] == '$' && cs[k - 1] != '\\' && cs.get(k + 1) != Some(&'$')) {
                if cur >= i && cur <= j + 1 {
                    let src: String = cs[i + 1..j].iter().collect();
                    if !src.trim().is_empty() && crate::is_short_math_expr(&src) {
                        return Some((src.trim().to_string(), false));
                    }
                }
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    None
}

// =========================================================== Table editing
#[derive(Clone, Copy, Debug)]
pub enum TableOp {
    AddRowBelow,
    DeleteRow,
    AddColRight,
    DeleteCol,
}

fn split_md_row(line: &str) -> Vec<String> {
    let t = line.trim();
    let inner = t.strip_prefix('|').unwrap_or(t);
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    inner.split('|').map(|c| c.trim().to_string()).collect()
}

pub fn edit_markdown_table(text: &str, cursor_char: usize, op: TableOp) -> Option<(String, usize)> {
    let lines: Vec<String> = text.split('\n').map(|l| l.to_string()).collect();
    let cur_line = text.chars().take(cursor_char).filter(|&c| c == '\n').count();
    let is_t = |l: &str| {
        let t = l.trim();
        t.starts_with('|') && t.matches('|').count() >= 2
    };
    if cur_line >= lines.len() || !is_t(&lines[cur_line]) {
        return None;
    }
    let mut a = cur_line;
    while a > 0 && is_t(&lines[a - 1]) {
        a -= 1;
    }
    let mut b = cur_line;
    while b + 1 < lines.len() && is_t(&lines[b + 1]) {
        b += 1;
    }
    let mut tbl_rows: Vec<Vec<String>> = lines[a..=b].iter().map(|l| split_md_row(l)).collect();
    let ncols = tbl_rows.iter().map(|r| r.len()).max().unwrap_or(1).max(1);
    let rel_row = cur_line - a;
    match op {
        TableOp::AddRowBelow => {
            let insert_at = if rel_row == 0 { (rel_row + 2).min(tbl_rows.len()) } else { rel_row + 1 };
            tbl_rows.insert(insert_at, vec![String::new(); ncols]);
        }
        TableOp::DeleteRow => {
            if rel_row <= 1 || tbl_rows.len() <= 2 {
                return None; // Khong xoa dong tieu de hoac dong phan cach
            }
            tbl_rows.remove(rel_row);
        }
        TableOp::AddColRight => {
            for (ri, r) in tbl_rows.iter_mut().enumerate() {
                r.push(if ri == 1 { "---".into() } else { String::new() });
            }
        }
        TableOp::DeleteCol => {
            if ncols <= 1 {
                return None;
            }
            for r in tbl_rows.iter_mut() {
                if !r.is_empty() {
                    r.pop();
                }
            }
        }
    }
    let formatted: Vec<String> = tbl_rows
        .iter()
        .map(|r| format!("| {} |", r.iter().map(|c| c.as_str()).collect::<Vec<_>>().join(" | ")))
        .collect();
    let aligned = crate::features::align_table_lines(&formatted);
    let mut all = lines.clone();
    all.splice(a..=b, aligned);
    let new_text = all.join("\n");
    let off: usize = all[..a].iter().map(|l| l.chars().count() + 1).sum();
    Some((new_text, off))
}

// =========================================================== Folder tree & search
#[derive(Clone, Debug)]
pub struct TreeRow {
    pub path: PathBuf,
    pub name: String,
    pub depth: usize,
    pub is_dir: bool,
}

fn should_skip_dir(name: &str) -> bool {
    matches!(name, ".git" | "target" | "node_modules" | "$RECYCLE.BIN" | "System Volume Information")
}

pub fn build_folder_tree(root: &Path, expanded: &HashSet<PathBuf>, depth: usize, out: &mut Vec<TreeRow>) {
    if depth > 5 || out.len() > 600 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(root) else { return };
    let mut dirs = Vec::new();
    let mut files = Vec::new();
    for e in rd.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().into_owned();
        if p.is_dir() {
            if !should_skip_dir(&name) && !name.starts_with('.') {
                dirs.push((name, p));
            }
        } else if crate::is_md_path(&p) {
            files.push((name, p));
        }
    }
    dirs.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    files.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    for (name, p) in dirs {
        let is_exp = expanded.contains(&p);
        out.push(TreeRow { path: p.clone(), name, depth, is_dir: true });
        if is_exp {
            build_folder_tree(&p, expanded, depth + 1, out);
        }
    }
    for (name, p) in files {
        out.push(TreeRow { path: p, name, depth, is_dir: false });
    }
}

#[derive(Clone, Debug)]
pub struct SearchHit {
    pub path: PathBuf,
    pub rel_name: String,
    pub line: usize,
    pub snippet: String,
}

fn search_walk(root: &Path, cur: &Path, q_fold: &str, depth: usize, hits: &mut Vec<SearchHit>, max_hits: usize) {
    if depth > 5 || hits.len() >= max_hits {
        return;
    }
    let Ok(rd) = std::fs::read_dir(cur) else { return };
    let mut paths: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    paths.sort();
    for p in paths {
        if hits.len() >= max_hits {
            break;
        }
        if p.is_dir() {
            let name = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            if !should_skip_dir(&name) && !name.starts_with('.') {
                search_walk(root, &p, q_fold, depth + 1, hits, max_hits);
            }
        } else if crate::is_md_path(&p) {
            if let Ok(content) = std::fs::read_to_string(&p) {
                let rel = p.strip_prefix(root).unwrap_or(&p).to_string_lossy().replace('\\', "/");
                for (li, line) in content.lines().enumerate() {
                    if crate::features::fold_vi(line).contains(q_fold) {
                        let snip: String = line.trim().chars().take(90).collect();
                        hits.push(SearchHit {
                            path: p.clone(),
                            rel_name: rel.clone(),
                            line: li + 1,
                            snippet: snip,
                        });
                        if hits.len() >= max_hits {
                            break;
                        }
                    }
                }
            }
        }
    }
}

pub fn search_in_folder(root: &Path, query: &str, max_hits: usize) -> Vec<SearchHit> {
    let q_fold = crate::features::fold_vi(query.trim());
    if q_fold.is_empty() {
        return Vec::new();
    }
    let mut hits = Vec::new();
    search_walk(root, root, &q_fold, 0, &mut hits, max_hits);
    hits
}

fn normalize_explorer_path(path: &Path) -> String {
    let raw = path.to_string_lossy().replace('/', "\\");
    let s = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
    let s = s.strip_suffix(r"\.").unwrap_or(s);
    if s.len() > 3 {
        s.trim_end_matches('\\').to_string()
    } else {
        s.to_string()
    }
}

pub fn reveal_in_explorer(path: &Path) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let cleaned = normalize_explorer_path(path);
        let is_dir = Path::new(&cleaned).is_dir();
        let mut cmd = std::process::Command::new("explorer");
        if is_dir {
            // Mo thang thu muc (khong dung /select, vi Explorer se chon thu muc cha hoac ve Trang chu).
            cmd.arg(&cleaned);
        } else {
            // Explorer tu tach `/select,"<duong dan>"`; dung raw_arg de tranh Rust boc ca `/select,` vao ngoac kep khi co khoang trang.
            cmd.raw_arg(format!("/select,\"{cleaned}\""));
        }
        let _ = cmd.spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = path;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_excel_tsv_to_markdown_table() {
        let tsv = "STT\tVị trí\tChiều dày\r\n1\tKP 12+400\t7.4\r\n2\tKP 14+100\t10.2\r\n";
        let md = tsv_to_markdown_table(tsv).expect("phai nhan dien TSV");
        assert!(md.contains("| STT | Vị trí | Chiều dày |"), "{md}");
        assert!(md.contains("| --- | --- | --- |"), "{md}");
        assert!(md.contains("| 1 | KP 12+400 | 7.4 |"), "{md}");
        assert!(tsv_to_markdown_table("chi mot dong khong co tab").is_none());
    }

    #[test]
    fn toggles_task_checkbox_safely() {
        let src = "- [ ] Viec 1\n```\n- [ ] Khong doi trong code\n```\n- [x] Viec 2\n";
        let t1 = toggle_nth_task_checkbox(src, 0).unwrap();
        assert!(t1.starts_with("- [x] Viec 1"), "{t1}");
        assert!(t1.contains("```\n- [ ] Khong doi trong code\n```"), "{t1}");
        let t2 = toggle_nth_task_checkbox(&t1, 1).unwrap();
        assert!(t2.contains("- [ ] Viec 2"), "{t2}");
    }

    #[test]
    fn smart_enter_and_indent() {
        assert_eq!(smart_enter_continuation("- Muc mot"), Some((false, "\n- ".into())));
        assert_eq!(smart_enter_continuation("  1. Buoc mot"), Some((false, "\n  2. ".into())));
        assert_eq!(smart_enter_continuation("- [x] Xong"), Some((false, "\n- [ ] ".into())));
        assert_eq!(smart_enter_continuation("- "), Some((true, String::new())));

        let (ind, na, nb) = indent_char_range("a\nb\nc", 0, 3, false);
        assert_eq!(ind, "  a\n  b\nc");
        assert_eq!((na, nb), (2, 7));
        let (out, _, _) = indent_char_range(&ind, na, nb, true);
        assert_eq!(out, "a\nb\nc");
    }

    #[test]
    fn detects_callout_and_table_ops() {
        let ast = crate::parse_markdown("> [!WARNING]\n> Canh bao an mon tai KP 12+400.\n");
        let Some(Block::Quote(inner)) = ast.first() else { panic!("{ast:?}") };
        let (kind, body) = split_callout_blocks(inner).expect("phai tach duoc callout");
        assert_eq!(kind, CalloutKind::Warning);
        assert!(!body.is_empty());

        let tbl = "| A | B |\n| --- | --- |\n| 1 | 2 |\n";
        let (added, _) = edit_markdown_table(tbl, 20, TableOp::AddRowBelow).unwrap();
        assert_eq!(added.lines().count(), 4, "{added}");
        let (col_added, _) = edit_markdown_table(tbl, 20, TableOp::AddColRight).unwrap();
        assert!(col_added.lines().next().unwrap().matches('|').count() == 4, "{col_added}");
    }

    #[test]
    fn normalize_explorer_path_cleans_dot_and_slashes() {
        assert_eq!(
            normalize_explorer_path(Path::new(r"d:/My Projects/Markdown Tabs/exports/.")),
            r"d:\My Projects\Markdown Tabs\exports"
        );
        assert_eq!(
            normalize_explorer_path(Path::new(r"\\?\D:\My Projects\exports\")),
            r"D:\My Projects\exports"
        );
        assert_eq!(
            normalize_explorer_path(Path::new(r"D:\")),
            r"D:\"
        );
    }
}
