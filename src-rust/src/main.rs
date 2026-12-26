// =====================================================================
//  Markdown Tabs — ban Rust native v0.1
//  * EXE native doc lap: khoi dong nhanh, icon rieng (khong phai icon Python)
//  * Single-instance: mo file .md thu hai tu Explorer -> mo TAB trong cua
//    so dang chay va nang cua so do len (truyen qua TCP loopback 127.0.0.1)
//  * Da tab, soan thao + xem truoc truc tiep, muc luc (TOC), sang/toi,
//    tim kiem, xuat HTML, khoi phuc phien, tu tai lai khi file doi tren dia
//  Gioi han v0.1 (so voi ban Python): chua co chuyen doi docx/pdf/...,
//  chua xuat PDF, anh trong preview hien o giu cho (chua tai anh).
// =====================================================================
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant, SystemTime};

mod docx;
mod export;
mod features;
mod fixer;
mod icons;
mod icons_data;
mod media;
mod syntax;
mod ui_tokens;
mod vn_tables;
mod math;
mod workspace;

use eframe::egui;
use egui::text::{CCursor, CCursorRange, LayoutJob};
use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId, RichText, TextFormat};
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};

// ------------------------------------------------------------------ consts
const APP_TITLE: &str = "Markdown Tabs";
const VERSION: &str = "1.1.0-rust";
const IPC_PORT: u16 = 47655;
const IPC_MAGIC: &str = "MDTABS/1";
const MD_EXTS: &[&str] = &["md", "markdown", "mdown", "mkd", "txt"];
static EGCTX: OnceLock<egui::Context> = OnceLock::new();

// ------------------------------------------------------- single instance
/// Neu da co instance khac dang chay: gui danh sach file sang cho no va
/// tra ve true (instance nay thoat ngay). Khong co thi tra ve false.
fn try_forward_to_running_instance(paths: &[PathBuf]) -> bool {
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], IPC_PORT));
    let mut stream = match TcpStream::connect_timeout(&addr, Duration::from_millis(350)) {
        Ok(s) => s,
        Err(_) => return false,
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(800)));
    let mut msg = String::from(IPC_MAGIC);
    msg.push('\n');
    for p in paths {
        msg.push_str(&p.to_string_lossy());
        msg.push('\n');
    }
    if stream.write_all(msg.as_bytes()).is_err() {
        return false;
    }
    let mut ack = [0u8; 2];
    match stream.read_exact(&mut ack) {
        Ok(()) => &ack == b"OK",
        Err(_) => false,
    }
}

enum IpcMsg {
    Open(Vec<PathBuf>),
}

/// Mo server lang nghe (instance chinh). Tra ve Receiver neu bind duoc cong.
fn start_ipc_server() -> Option<Receiver<IpcMsg>> {
    let listener = TcpListener::bind(("127.0.0.1", IPC_PORT)).ok()?;
    let (tx, rx): (Sender<IpcMsg>, Receiver<IpcMsg>) = channel();
    std::thread::spawn(move || {
        for conn in listener.incoming() {
            let mut stream = match conn {
                Ok(s) => s,
                Err(_) => continue,
            };
            let _ = stream.set_read_timeout(Some(Duration::from_millis(800)));
            let cloned = match stream.try_clone() {
                Ok(c) => c,
                Err(_) => continue,
            };
            let mut reader = BufReader::new(cloned);
            let mut first = String::new();
            if reader.read_line(&mut first).is_err() || first.trim() != IPC_MAGIC {
                continue;
            }
            let _ = stream.write_all(b"OK");
            let mut paths = Vec::new();
            let mut line = String::new();
            while reader.read_line(&mut line).is_ok() {
                let t = line.trim_end_matches(['\r', '\n']);
                if t.is_empty() {
                    break;
                }
                paths.push(PathBuf::from(t));
                line = String::new();
            }
            let _ = tx.send(IpcMsg::Open(paths));
            if let Some(ctx) = EGCTX.get() {
                ctx.request_repaint();
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
        }
    });
    Some(rx)
}

// ---------------------------------------------------------------- helpers
fn is_md_path(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .map(|e| MD_EXTS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Enc {
    Utf8,
    Utf8Bom,
    Cp1258,
}
impl Enc {
    fn label(self) -> &'static str {
        match self {
            Enc::Utf8 => "UTF-8",
            Enc::Utf8Bom => "UTF-8 BOM",
            Enc::Cp1258 => "Windows-1258",
        }
    }
}

fn decode_bytes(raw: &[u8]) -> (String, Enc) {
    if let Some(rest) = raw.strip_prefix(b"\xef\xbb\xbf") {
        return (String::from_utf8_lossy(rest).into_owned(), Enc::Utf8Bom);
    }
    match std::str::from_utf8(raw) {
        Ok(s) => (s.to_string(), Enc::Utf8),
        Err(_) => {
            let (cow, _, _) = encoding_rs::WINDOWS_1258.decode(raw);
            (cow.into_owned(), Enc::Cp1258)
        }
    }
}

fn encode_text(text: &str, enc: Enc) -> Vec<u8> {
    match enc {
        Enc::Utf8 => text.as_bytes().to_vec(),
        Enc::Utf8Bom => {
            let mut v = b"\xef\xbb\xbf".to_vec();
            v.extend_from_slice(text.as_bytes());
            v
        }
        Enc::Cp1258 => encoding_rs::WINDOWS_1258.encode(text).0.into_owned(),
    }
}

fn config_dir() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata).join("MarkdownTabs");
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        return PathBuf::from(xdg).join("MarkdownTabs");
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".config").join("MarkdownTabs")
}

fn hash_text(s: &str) -> u64 {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

// ------------------------------------------------------------ markdown AST
#[derive(Clone, Debug)]
struct Span {
    text: String,
    strong: bool,
    em: bool,
    code: bool,
    strike: bool,
    link: Option<String>,
    image: Option<String>,
    /// Some(display) = cong thuc LaTeX (text la ma nguon); display = true -> cong thuc rieng dong
    math: Option<bool>,
}

impl Span {
    fn plain(text: String) -> Self {
        Span { text, strong: false, em: false, code: false, strike: false, link: None, image: None, math: None }
    }
}

#[derive(Clone, Debug)]
enum Block {
    Paragraph(Vec<Span>),
    Heading(u8, Vec<Span>, usize), // level, spans, char-offset trong nguon
    Code(String, String),         // ngon ngu, noi dung
    List { ordered: bool, items: Vec<Vec<Block>> },
    Quote(Vec<Block>),
    Table { head: Vec<Vec<Span>>, rows: Vec<Vec<Vec<Span>>>, aligns: Vec<Align> },
    Rule,
    Html(String),
}

/// Can le cot bang (dong `|:--|:-:|--:|`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Align {
    Left,
    Center,
    Right,
}

impl Align {
    fn of(a: pulldown_cmark::Alignment) -> Align {
        match a {
            pulldown_cmark::Alignment::Center => Align::Center,
            pulldown_cmark::Alignment::Right => Align::Right,
            _ => Align::Left,
        }
    }
}

#[derive(Clone)]
struct Style {
    strong: bool,
    em: bool,
    strike: bool,
    link: Option<String>,
    image: Option<String>,
}

#[derive(PartialEq, Clone, Copy, Debug)]
enum FrameKind {
    Root,
    Quote,
    List,
    Item,
    Table,
}

struct Frame {
    kind: FrameKind,
    blocks: Vec<Block>,
    list_ordered: bool,
    list_items: Vec<Vec<Block>>,
    tbl_head: Vec<Vec<Span>>,
    tbl_rows: Vec<Vec<Vec<Span>>>,
    tbl_row: Vec<Vec<Span>>,
    tbl_aligns: Vec<Align>,
}

impl Frame {
    fn new(kind: FrameKind) -> Self {
        Frame {
            kind,
            blocks: Vec::new(),
            list_ordered: false,
            list_items: Vec::new(),
            tbl_head: Vec::new(),
            tbl_rows: Vec::new(),
            tbl_row: Vec::new(),
            tbl_aligns: Vec::new(),
        }
    }
}

struct MdParser {
    frames: Vec<Frame>,
    spans: Vec<Span>,
    style: Style,
    style_stack: Vec<Style>,
    pending: Option<Pending>,
    in_code: bool,
    code_info: String,
    code_text: String,
    in_table_head: bool,
    in_cell: bool,
}

#[derive(Clone)]
enum Pending {
    Paragraph,
    Heading(u8, usize),
    Footnote(String),
}

impl MdParser {
    fn new() -> Self {
        MdParser {
            frames: vec![Frame::new(FrameKind::Root)],
            spans: Vec::new(),
            style: Style { strong: false, em: false, strike: false, link: None, image: None },
            style_stack: Vec::new(),
            pending: None,
            in_code: false,
            code_info: String::new(),
            code_text: String::new(),
            in_table_head: false,
            in_cell: false,
        }
    }

    fn top(&mut self) -> &mut Frame {
        self.frames.last_mut().expect("frame stack")
    }

    fn push_span(&mut self, text: String) {
        if text.is_empty() {
            return;
        }
        let st = &self.style;
        self.spans.push(Span {
            text,
            strong: st.strong,
            em: st.em,
            code: false,
            strike: st.strike,
            link: st.link.clone(),
            image: st.image.clone(),
            math: None,
        });
    }

    fn flush_pending(&mut self) {
        let spans = std::mem::take(&mut self.spans);
        let block = match self.pending.take() {
            Some(Pending::Paragraph) => Block::Paragraph(spans),
            Some(Pending::Heading(lvl, off)) => Block::Heading(lvl, spans, off),
            Some(Pending::Footnote(name)) => {
                let mut s = vec![Span::plain(format!("[{name}]: "))];
                s.extend(spans);
                Block::Paragraph(s)
            }
            None => {
                if spans.is_empty() {
                    return;
                }
                Block::Paragraph(spans)
            }
        };
        self.top().blocks.push(block);
    }

    fn run(mut self, text: &str) -> Vec<Block> {
        let mut opts = Options::empty();
        opts.insert(Options::ENABLE_TABLES);
        opts.insert(Options::ENABLE_TASKLISTS);
        opts.insert(Options::ENABLE_STRIKETHROUGH);
        opts.insert(Options::ENABLE_FOOTNOTES);
        opts.insert(Options::ENABLE_MATH);
        let parser = Parser::new_ext(text, opts).into_offset_iter();
        for (event, range) in parser {
            match event {
                Event::Start(tag) => self.start_tag(tag, range.start, text),
                Event::End(end) => self.end_tag(end),
                Event::Text(t) => {
                    if self.in_code {
                        self.code_text.push_str(&t);
                    } else {
                        self.push_span(t.to_string());
                    }
                }
                Event::Code(t) => {
                    let st = &self.style;
                    self.spans.push(Span {
                        text: t.to_string(),
                        strong: st.strong,
                        em: st.em,
                        code: true,
                        strike: false,
                        link: st.link.clone(),
                        image: None,
                        math: None,
                    });
                }
                Event::InlineMath(t) => {
                    let mut sp = Span::plain(t.to_string());
                    sp.math = Some(false);
                    self.spans.push(sp);
                }
                Event::DisplayMath(t) => {
                    let mut sp = Span::plain(t.to_string());
                    sp.math = Some(true);
                    self.spans.push(sp);
                }
                Event::SoftBreak => self.push_span(" ".into()),
                Event::HardBreak => self.push_span("\n".into()),
                Event::TaskListMarker(done) => {
                    self.push_span(if done { "☑ ".into() } else { "☐ ".into() })
                }
                Event::Html(t) | Event::InlineHtml(t) => {
                    if self.in_code {
                        self.code_text.push_str(&t);
                    } else if is_br_tag(&t) {
                        // <br> trong o bang / doan van -> xuong dong that
                        self.push_span("\n".into());
                    } else {
                        let mut s = Span::plain(t.to_string());
                        s.code = true;
                        self.spans.push(s);
                    }
                }
                Event::FootnoteReference(name) => {
                    self.push_span(format!("[^{name}]"))
                }
                Event::Rule => {
                    self.flush_pending();
                    self.top().blocks.push(Block::Rule)
                }
                #[allow(unreachable_patterns)]
                _ => {}
            }
        }
        self.flush_pending();
        let mut root = self.frames.pop().expect("root frame");
        std::mem::take(&mut root.blocks)
    }

    fn start_tag(&mut self, tag: Tag, offset: usize, src: &str) {
        match tag {
            Tag::Paragraph => self.pending = Some(Pending::Paragraph),
            Tag::Heading { level, .. } => {
                let lvl = match level {
                    HeadingLevel::H1 => 1,
                    HeadingLevel::H2 => 2,
                    HeadingLevel::H3 => 3,
                    HeadingLevel::H4 => 4,
                    HeadingLevel::H5 => 5,
                    HeadingLevel::H6 => 6,
                };
                // offset theo byte -> doi sang char index de dung cho editor
                let char_off = src[..offset.min(src.len())].chars().count();
                self.pending = Some(Pending::Heading(lvl, char_off));
            }
            Tag::CodeBlock(info) => {
                self.flush_pending();
                self.in_code = true;
                self.code_text.clear();
                self.code_info = match info {
                    pulldown_cmark::CodeBlockKind::Fenced(lang) => lang.to_string(),
                    pulldown_cmark::CodeBlockKind::Indented => String::new(),
                };
            }
            Tag::List(start) => {
                self.flush_pending();
                let mut f = Frame::new(FrameKind::List);
                f.list_ordered = start.is_some();
                self.frames.push(f);
            }
            Tag::Item => self.frames.push(Frame::new(FrameKind::Item)),
            Tag::BlockQuote(_) => {
                self.flush_pending();
                self.frames.push(Frame::new(FrameKind::Quote))
            }
            Tag::Table(aligns) => {
                self.flush_pending();
                let mut f = Frame::new(FrameKind::Table);
                f.tbl_aligns = aligns.iter().map(|a| Align::of(*a)).collect();
                self.frames.push(f)
            }
            Tag::TableHead => {
                self.in_table_head = true;
                if let Some(f) = self.frames.last_mut() {
                    f.tbl_row = Vec::new();
                }
            }
            Tag::TableRow => {
                if let Some(f) = self.frames.last_mut() {
                    f.tbl_row = Vec::new();
                }
            }
            Tag::TableCell => {
                self.in_cell = true;
                self.spans = Vec::new();
            }
            Tag::Emphasis => {
                self.style_stack.push(self.style.clone());
                self.style.em = true;
            }
            Tag::Strong => {
                self.style_stack.push(self.style.clone());
                self.style.strong = true;
            }
            Tag::Strikethrough => {
                self.style_stack.push(self.style.clone());
                self.style.strike = true;
            }
            Tag::Link { dest_url, .. } => {
                self.style_stack.push(self.style.clone());
                self.style.link = Some(dest_url.to_string());
            }
            Tag::Image { dest_url, .. } => {
                self.style_stack.push(self.style.clone());
                self.style.image = Some(dest_url.to_string());
            }
            Tag::FootnoteDefinition(name) => {
                self.pending = Some(Pending::Footnote(name.to_string()))
            }
            Tag::HtmlBlock => {
                self.flush_pending();
                self.in_code = true;
                self.code_text.clear();
                self.code_info = "html".into();
            }
            _ => {}
        }
    }

    fn end_tag(&mut self, end: TagEnd) {
        match end {
            TagEnd::Paragraph | TagEnd::FootnoteDefinition => self.flush_pending(),
            TagEnd::Heading(_) => self.flush_pending(),
            TagEnd::CodeBlock => {
                self.in_code = false;
                let text = std::mem::take(&mut self.code_text);
                let info = std::mem::take(&mut self.code_info);
                self.top().blocks.push(Block::Code(info, text));
            }
            TagEnd::HtmlBlock => {
                self.in_code = false;
                let text = std::mem::take(&mut self.code_text);
                self.top().blocks.push(Block::Html(text));
            }
            TagEnd::Item => {
                self.flush_pending();
                if let Some(mut f) = self.frames.pop() {
                    if f.kind == FrameKind::Item {
                        let blocks = std::mem::take(&mut f.blocks);
                        self.top().list_items.push(blocks);
                    }
                }
            }
            TagEnd::List(_) => {
                if let Some(mut f) = self.frames.pop() {
                    let items = std::mem::take(&mut f.list_items);
                    let ordered = f.list_ordered;
                    self.top().blocks.push(Block::List { ordered, items });
                }
            }
            TagEnd::BlockQuote(_) => {
                self.flush_pending();
                if let Some(mut f) = self.frames.pop() {
                    let blocks = std::mem::take(&mut f.blocks);
                    self.top().blocks.push(Block::Quote(blocks));
                }
            }
            TagEnd::Table => {
                if let Some(mut f) = self.frames.pop() {
                    let head = std::mem::take(&mut f.tbl_head);
                    let rows = std::mem::take(&mut f.tbl_rows);
                    let aligns = std::mem::take(&mut f.tbl_aligns);
                    self.top().blocks.push(Block::Table { head, rows, aligns });
                }
            }
            TagEnd::TableHead => {
                self.in_table_head = false;
                if let Some(f) = self.frames.last_mut() {
                    f.tbl_head = std::mem::take(&mut f.tbl_row);
                }
            }
            TagEnd::TableRow => {
                if let Some(f) = self.frames.last_mut() {
                    let row = std::mem::take(&mut f.tbl_row);
                    f.tbl_rows.push(row);
                }
            }
            TagEnd::TableCell => {
                self.in_cell = false;
                let cell = std::mem::take(&mut self.spans);
                if let Some(f) = self.frames.last_mut() {
                    f.tbl_row.push(cell);
                }
            }
            TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough | TagEnd::Link
            | TagEnd::Image => {
                if let Some(prev) = self.style_stack.pop() {
                    self.style = prev;
                }
            }
            _ => {}
        }
    }
}

/// `<br>`, `<br/>`, `<br />` (khong phan biet hoa thuong).
fn is_br_tag(t: &str) -> bool {
    let s: String = t.trim().chars().filter(|c| !c.is_whitespace()).collect::<String>().to_ascii_lowercase();
    matches!(s.as_str(), "<br>" | "<br/>")
}

fn is_short_math_expr(s: &str) -> bool {
    let t = s.trim();
    if t.is_empty() || t.chars().count() > 40 {
        return false;
    }
    let math_unicode = "±×÷≤≥≈≠∞αβγδεζηθλμπρστφωΔΣΩ·–—";
    if t.chars().any(|c| !c.is_ascii() && !math_unicode.contains(c)) {
        return false;
    }
    t.chars().any(|c| matches!(c, '\\' | '=' | '+' | '^' | '_' | '<' | '>'))
}

/// Thoat dau `$` tien te (vd. `$0,777`, `$8,5/thang`, `**$0,5361/h**`) tren ban sao truoc khi
/// parse AST de pulldown-cmark khong nhan nham thanh InlineMath khong lo; khong sua doc.text goc.
fn escape_currency_for_parse(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 32);
    let mut in_fence = false;
    let mut in_disp = false;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            out.push_str(line);
            continue;
        }
        if in_fence {
            out.push_str(line);
            continue;
        }
        let cs: Vec<char> = line.chars().collect();
        let n = cs.len();
        let mut i = 0;
        let mut in_code = false;
        while i < n {
            let c = cs[i];
            if c == '`' {
                in_code = !in_code;
                out.push(c);
                i += 1;
                continue;
            }
            if !in_code && c == '$' && i + 1 < n && cs[i + 1] == '$' {
                in_disp = !in_disp;
                out.push_str("$$");
                i += 2;
                continue;
            }
            if !in_code && !in_disp && c == '$' && i + 1 < n && cs[i + 1].is_ascii_digit() {
                let prev_ok = i == 0 || (!cs[i - 1].is_alphanumeric() && cs[i - 1] != '\\');
                if prev_ok {
                    let mut j = i + 1;
                    while j < n
                        && (cs[j].is_ascii_digit()
                            || ((cs[j] == '.' || cs[j] == ',') && j + 1 < n && cs[j + 1].is_ascii_digit()))
                    {
                        j += 1;
                    }
                    let after = cs.get(j).copied();
                    if after != Some('$') {
                        let ok_after = match after {
                            None => true,
                            Some(a) => {
                                a.is_whitespace()
                                    || matches!(
                                        a,
                                        '.' | ',' | ';' | ':' | ')' | ']' | '!' | '?' | '/' | '-'
                                            | '\u{2013}' | '\u{2014}' | '*' | '~' | '…'
                                    )
                            }
                        };
                        if ok_after {
                            let limit = n.min(i + 42);
                            let close_idx = (j..limit).find(|&k| cs[k] == '$' && (k == 0 || cs[k - 1] != '\\'));
                            let is_real_math = close_idx.map_or(false, |k| {
                                let inner: String = cs[i + 1..k].iter().collect();
                                is_short_math_expr(&inner)
                            });
                            if !is_real_math {
                                out.push_str("\\$");
                                i += 1;
                                continue;
                            }
                        }
                    }
                }
            }
            out.push(c);
            i += 1;
        }
    }
    out
}

fn parse_markdown(text: &str) -> Vec<Block> {
    let safe = escape_currency_for_parse(text);
    MdParser::new().run(&safe)
}

#[derive(Clone, Debug)]
struct TocEntry {
    level: u8,
    title: String,
    char_offset: usize,
}

fn toc_of(blocks: &[Block], out: &mut Vec<TocEntry>) {
    for b in blocks {
        match b {
            Block::Heading(lvl, spans, off) => {
                let title: String = spans.iter().map(|s| s.text.as_str()).collect();
                out.push(TocEntry { level: *lvl, title, char_offset: *off });
            }
            Block::Quote(inner) => toc_of(inner, out),
            Block::List { items, .. } => {
                for it in items {
                    toc_of(it, out);
                }
            }
            _ => {}
        }
    }
}

// ------------------------------------------------------- preview renderer
enum PreviewAction {
    OpenUrl(String),
    OpenFile(PathBuf),
    Anchor(String),
    ToggleTask(usize),
    OpenLightbox { dest: String, alt: String },
}

fn link_color(ui: &egui::Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(88, 166, 255)
    } else {
        Color32::from_rgb(9, 105, 218)
    }
}

fn spans_to_job(spans: &[Span], size: f32, bold_all: bool, ui: &egui::Ui, cell_w: Option<f32>) -> LayoutJob {
    let mut job = LayoutJob::default();
    let base = ui.visuals().text_color();
    let body_fam = ui
        .style()
        .text_styles
        .get(&egui::TextStyle::Body)
        .map(|f| f.family.clone())
        .unwrap_or(FontFamily::Proportional);
    for s in spans {
        let mut fmt = TextFormat {
            font_id: if s.code {
                FontId::monospace(size - 1.5)
            } else {
                FontId::new(size, body_fam.clone())
            },
            color: if s.code {
                Color32::from_rgb(207, 110, 32)
            } else {
                base
            },
            italics: s.em,
            ..Default::default()
        };
        if s.strong || bold_all {
            fmt.color = base; // egui khong co bold that trong 1 font; dung mau dam + font bold family
            fmt.font_id = FontId::new(
                size,
                egui::FontFamily::Name("InterSemiBold".into()),
            );
            if s.code {
                fmt.font_id = FontId::monospace(size - 1.5);
            }
        }
        if s.strike {
            fmt.strikethrough = egui::Stroke::new(1.0_f32, base);
        }
        if s.code {
            fmt.background = ui.visuals().faint_bg_color;
        }
        job.append(&s.text, 0.0, fmt);
    }
    let full_text: String = spans.iter().map(|s| s.text.as_str()).collect();
    let tok_limit = match cell_w {
        Some(cw) => {
            let char_px = (size * 0.52).max(4.5);
            (((cw - 6.0) / char_px).floor() as usize).clamp(4, 36)
        }
        None => 40,
    };
    let long_tok = full_text.split_whitespace().any(|w| w.chars().count() > tok_limit);
    job.wrap.max_width = f32::INFINITY; // Label.wrap_mode(Wrap) tu gan dung chieu rong kha dung
    // Uu tien ngat theo tu binh thuong; chi be giua chuoi khi token dai hon be rong cot/dong
    job.wrap.break_anywhere = long_tok;
    job
}

fn spans_have_link(spans: &[Span]) -> bool {
    spans.iter().any(|s| s.link.is_some() || s.image.is_some() || s.math.is_some())
}

/// Ve mot cong thuc (inline hoac display) vao `ui`; tra ve response.
/// Ho tro chuyen doi MathType (ve dep) <-> LaTeX (ma nguon goc) theo tung cong thuc hoac toan cuc.
fn show_math(ui: &mut egui::Ui, src: &str, display: bool, size: f32, id_seed: &mut u64) -> egui::Response {
    *id_seed += 1;
    let mid = *id_seed;
    let global_latex = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(egui::Id::new("md-math-latex")))
        .unwrap_or(false);
    let toggled = ui
        .ctx()
        .data(|d| d.get_temp::<HashSet<u64>>(egui::Id::new("md-math-overrides")))
        .map_or(false, |s| s.contains(&mid));
    let show_raw = global_latex ^ toggled;
    let trimmed = src.trim();
    let dark = ui.visuals().dark_mode;
    let avail_w = ui.available_width().max(60.0);

    if show_raw {
        let delim = if display { "$$" } else { "$" };
        let raw_txt = if display {
            format!("$$\n{trimmed}\n$$")
        } else {
            format!("{delim}{trimmed}{delim}")
        };
        let raw_col = if dark { rgb(110, 231, 183) } else { rgb(4, 120, 87) };
        let raw_bg = if dark { rgb(13, 17, 23) } else if is_sepia() { rgb(238, 230, 212) } else { rgb(241, 248, 244) };
        if display {
            let mut resp_opt = None;
            egui::Frame::default()
                .fill(raw_bg)
                .stroke(egui::Stroke::new(1.0_f32, border_color(dark)))
                .rounding(egui::Rounding::same(8.0))
                .inner_margin(egui::Margin::symmetric(14.0, 10.0))
                .show(ui, |ui| {
                    let cw = (avail_w - 28.0).max(60.0);
                    ui.set_min_width(cw);
                    ui.set_max_width(cw);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("LaTeX").size(10.5).strong().color(raw_col));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            if ui.add(egui::Button::new(RichText::new("Sao chép").size(11.0)).min_size(egui::vec2(0.0, 20.0))).clicked() {
                                ui.ctx().copy_text(raw_txt.clone());
                            }
                            if ui.add(egui::Button::new(RichText::new("MathType").size(11.0)).min_size(egui::vec2(0.0, 20.0))).clicked() {
                                ui.ctx().data_mut(|d| {
                                    let mut v = d.get_temp::<Vec<u64>>(egui::Id::new("md-math-toggle-req")).unwrap_or_default();
                                    v.push(mid);
                                    d.insert_temp(egui::Id::new("md-math-toggle-req"), v);
                                });
                            }
                        });
                    });
                    ui.add_space(4.0);
                    let r = ui.add(
                        egui::Label::new(
                            RichText::new(&raw_txt)
                                .font(FontId::monospace((size * 0.88).max(11.0)))
                                .color(raw_col),
                        )
                        .wrap_mode(egui::TextWrapMode::Wrap),
                    );
                    resp_opt = Some(r);
                });
            return resp_opt.unwrap();
        } else {
            let r = ui.add(
                egui::Label::new(
                    RichText::new(&raw_txt)
                        .font(FontId::monospace((size * 0.86).max(10.5)))
                        .color(raw_col)
                        .background_color(raw_bg),
                )
                .sense(egui::Sense::click()),
            )
            .on_hover_text("Bấm để xem dạng MathType");
            if r.clicked() {
                ui.ctx().data_mut(|d| {
                    let mut v = d.get_temp::<Vec<u64>>(egui::Id::new("md-math-toggle-req")).unwrap_or_default();
                    v.push(mid);
                    d.insert_temp(egui::Id::new("md-math-toggle-req"), v);
                });
            }
            return r;
        }
    }

    let color = ui.visuals().text_color();
    let msize = if display { size * 1.22 } else { size * 1.06 };
    let mb = math::layout(ui.ctx(), trimmed, display, msize, color);
    let h = mb.asc + mb.desc;
    let (mut pad_top, mut pad_bot) = (0.0f32, 0.0f32);
    if !display {
        let c = 0.36 * size;
        let cb = (mb.asc - mb.desc) / 2.0;
        if cb < c {
            pad_top = 2.0 * (c - cb);
        } else {
            pad_bot = 2.0 * (cb - c);
        }
    }
    let box_sz = egui::vec2(mb.w + 2.0, h + 2.0 + pad_top + pad_bot);
    let paint_box = |ui: &mut egui::Ui| -> egui::Response {
        let (rect, resp) = ui.allocate_exact_size(box_sz, egui::Sense::click());
        if ui.is_rect_visible(rect) {
            let painter = ui.painter_at(rect.expand(4.0));
            mb.paint(&painter, rect.min + egui::vec2(1.0, 1.0 + pad_top));
            if mb.has_error {
                painter.line_segment(
                    [rect.left_bottom() - egui::vec2(0.0, pad_bot), rect.right_bottom() - egui::vec2(0.0, pad_bot)],
                    egui::Stroke::new(1.0_f32, Color32::from_rgb(220, 70, 70)),
                );
            }
        }
        resp
    };
    let resp = if display && avail_w > 120.0 {
        let card_bg = if dark { rgb(17, 23, 34) } else if is_sepia() { rgb(242, 234, 217) } else { rgb(246, 248, 251) };
        let fr = egui::Frame::default()
            .fill(card_bg)
            .stroke(egui::Stroke::new(1.0_f32, border_color(dark)))
            .rounding(egui::Rounding::same(8.0))
            .inner_margin(egui::Margin::symmetric(14.0, 10.0))
            .show(ui, |ui| {
                let inner_w = (avail_w - 30.0).max(60.0);
                ui.set_min_width(inner_w);
                ui.set_max_width(inner_w);
                let out = ui.vertical_centered(|ui| {
                    if box_sz.x > inner_w {
                        egui::ScrollArea::horizontal()
                            .id_salt(("math-hscroll", mid))
                            .max_width(inner_w)
                            .auto_shrink([false, true])
                            .show(ui, |ui| paint_box(ui))
                            .inner
                    } else {
                        paint_box(ui)
                    }
                });
                out.inner
            });
        // Nut nho goc phai khi re chuot len the cong thuc: xem LaTeX / Sao chep
        if ui.rect_contains_pointer(fr.response.rect) {
            let btn_rect = egui::Rect::from_min_size(
                egui::pos2(fr.response.rect.right() - 122.0, fr.response.rect.top() + 5.0),
                egui::vec2(116.0, 22.0),
            );
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(btn_rect), |ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if ui.add(egui::Button::new(RichText::new("Chép").size(10.5)).min_size(egui::vec2(0.0, 19.0))).clicked() {
                        ui.ctx().copy_text(format!("$$\n{trimmed}\n$$"));
                    }
                    if ui.add(egui::Button::new(RichText::new("LaTeX").size(10.5)).min_size(egui::vec2(0.0, 19.0))).clicked() {
                        ui.ctx().data_mut(|d| {
                            let mut v = d.get_temp::<Vec<u64>>(egui::Id::new("md-math-toggle-req")).unwrap_or_default();
                            v.push(mid);
                            d.insert_temp(egui::Id::new("md-math-toggle-req"), v);
                        });
                    }
                });
            });
        }
        fr.inner
    } else if box_sz.x > avail_w {
        egui::ScrollArea::horizontal()
            .id_salt(("math-hscroll", mid))
            .max_width(avail_w)
            .auto_shrink([false, true])
            .show(ui, |ui| paint_box(ui))
            .inner
    } else {
        paint_box(ui)
    };
    if !display && resp.clicked() {
        ui.ctx().data_mut(|d| {
            let mut v = d.get_temp::<Vec<u64>>(egui::Id::new("md-math-toggle-req")).unwrap_or_default();
            v.push(mid);
            d.insert_temp(egui::Id::new("md-math-toggle-req"), v);
        });
    }
    if mb.has_error {
        resp.on_hover_text("Công thức có lệnh LaTeX chưa hỗ trợ (đã hiển thị nguyên văn lệnh đó). Dùng Công cụ ▸ Kiểm tra công thức.")
    } else if !display {
        resp.on_hover_text(format!("{trimmed}\n(Bấm để chuyển LaTeX / MathType)"))
    } else {
        resp
    }
}

/// Ve mot khoi spans: neu co link/anh thi ve tung span (link bam duoc),
/// khong thi gop 1 LayoutJob cho dep.
type ImgCache = std::collections::HashMap<PathBuf, Option<egui::TextureHandle>>;

fn texture_from_image(ctx: &egui::Context, name: &str, img: image::DynamicImage) -> Option<egui::TextureHandle> {
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    if w == 0 || h == 0 {
        return None;
    }
    let ci = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw());
    Some(ctx.load_texture(format!("mdimg-{name}"), ci, egui::TextureOptions::LINEAR))
}

fn load_image_cached(cache: &mut ImgCache, ctx: &egui::Context, path: &Path) -> Option<egui::TextureHandle> {
    if let Some(v) = cache.get(path) {
        return v.clone();
    }
    let result = image::open(path).ok().and_then(|img| texture_from_image(ctx, &path.display().to_string(), img));
    cache.insert(path.to_path_buf(), result.clone());
    result
}

fn load_image_bytes_cached(cache: &mut ImgCache, ctx: &egui::Context, key: &str, bytes: &[u8]) -> Option<egui::TextureHandle> {
    let k = PathBuf::from(key);
    if let Some(v) = cache.get(&k) {
        return v.clone();
    }
    let result = image::load_from_memory(bytes).ok().and_then(|img| texture_from_image(ctx, key, img));
    cache.insert(k, result.clone());
    result
}

enum ImgState {
    Ready(egui::TextureHandle),
    Loading,
    Missing,
}

/// Anh cho xem truoc: tep cuc bo, data:, hoac http(s) (tai nen, ve lai khi xong).
fn image_texture(cache: &mut ImgCache, ctx: &egui::Context, dest: &str, doc_dir: &Path) -> ImgState {
    match media::classify(dest, doc_dir) {
        Some(media::Source::Local(p)) => match load_image_cached(cache, ctx, &p) {
            Some(t) => ImgState::Ready(t),
            None => ImgState::Missing,
        },
        Some(media::Source::Data(b)) => {
            let mut h = DefaultHasher::new();
            b.hash(&mut h);
            match load_image_bytes_cached(cache, ctx, &format!("data:{:x}", h.finish()), &b) {
                Some(t) => ImgState::Ready(t),
                None => ImgState::Missing,
            }
        }
        Some(media::Source::Remote(url)) => match media::remote_state(&url, Some(ctx.clone())) {
            media::RemoteState::Loading => ImgState::Loading,
            media::RemoteState::Failed => ImgState::Missing,
            media::RemoteState::Ready(b) => match load_image_bytes_cached(cache, ctx, &format!("remote:{url}"), &b) {
                Some(t) => ImgState::Ready(t),
                None => ImgState::Missing,
            },
        },
        None => ImgState::Missing,
    }
}

fn render_spans(
    ui: &mut egui::Ui,
    spans: &[Span],
    size: f32,
    bold_all: bool,
    doc_dir: &Path,
    actions: &mut Vec<PreviewAction>,
    id_seed: &mut u64,
    cache: &mut ImgCache,
    in_table: bool,
    zs: f32,
) {
    let cell_w = if in_table { Some(ui.available_width().max(24.0)) } else { None };
    if !spans_have_link(spans) {
        ui.add(
            egui::Label::new(spans_to_job(spans, size, bold_all, ui, cell_w))
                .wrap_mode(egui::TextWrapMode::Wrap),
        );
        return;
    }
    // doan chi gom mot cong thuc display -> can giua, rieng dong
    if let [only] = spans {
        if let Some(true) = only.math {
            ui.vertical_centered(|ui| {
                show_math(ui, &only.text, true, size, id_seed);
            });
            return;
        }
    }
    let wrap_w = ui.available_width().max(24.0);
    ui.horizontal_wrapped(|ui| {
        ui.set_max_width(wrap_w);
        ui.spacing_mut().item_spacing.x = 0.0;
        for s in spans {
            if let Some(disp) = s.math {
                show_math(ui, &s.text, disp, size, id_seed);
                continue;
            }
            if let Some(dest) = &s.image {
                let alt = if s.text.trim().is_empty() { "ảnh".to_string() } else { s.text.clone() };
                match image_texture(cache, ui.ctx(), dest, doc_dir) {
                    ImgState::Ready(tex) => {
                        let sz = tex.size_vec2();
                        let scale = (ui.available_width() / sz.x).min(420.0 * zs / sz.y).min(zs.max(0.2));
                        let img_resp = ui
                            .add(egui::Image::from_texture((tex.id(), sz * scale)).sense(egui::Sense::click()))
                            .on_hover_cursor(egui::CursorIcon::ZoomIn)
                            .on_hover_text(format!("{alt} — Bấm để phóng to ảnh"));
                        if img_resp.clicked() {
                            actions.push(PreviewAction::OpenLightbox { dest: dest.clone(), alt });
                        }
                    }
                    ImgState::Loading => {
                        ui.label(RichText::new(format!("Đang tải ảnh: {alt}…")).color(ui.visuals().weak_text_color()).italics());
                    }
                    ImgState::Missing => {
                        let shown: String = if dest.starts_with("data:") { "data:…".into() } else { dest.clone() };
                        ui.label(
                            RichText::new(format!("[Không tải được ảnh: {alt} → {shown}]"))
                                .color(ui.visuals().weak_text_color())
                                .italics(),
                        );
                    }
                }
                continue;
            }
            if let Some(dest) = &s.link {
                let mut ljob = LayoutJob::single_section(
                    s.text.clone(),
                    TextFormat {
                        font_id: FontId::proportional(size),
                        color: link_color(ui),
                        underline: egui::Stroke::new(1.0_f32, link_color(ui)),
                        ..Default::default()
                    },
                );
                let tok_limit = if in_table {
                    let char_px = (size * 0.52).max(4.5);
                    (((wrap_w - 6.0) / char_px).floor() as usize).clamp(4, 36)
                } else {
                    40
                };
                ljob.wrap.break_anywhere = s.text.split_whitespace().any(|w| w.chars().count() > tok_limit);
                let label = ui.add(
                    egui::Label::new(ljob)
                        .wrap_mode(egui::TextWrapMode::Wrap)
                        .sense(egui::Sense::click()),
                );
                if label.clicked() {
                    if let Some(anchor) = dest.strip_prefix('#') {
                        actions.push(PreviewAction::Anchor(anchor.to_string()));
                    } else if dest.starts_with("http://") || dest.starts_with("https://")
                        || dest.starts_with("mailto:")
                    {
                        actions.push(PreviewAction::OpenUrl(dest.clone()));
                    } else {
                        let p = PathBuf::from(dest.split('#').next().unwrap_or(dest));
                        let full = if p.is_absolute() { p } else { doc_dir.join(p) };
                        if is_md_path(&full) {
                            actions.push(PreviewAction::OpenFile(full));
                        } else {
                            actions.push(PreviewAction::OpenUrl(full.to_string_lossy().into_owned()));
                        }
                    }
                }
            } else {
                ui.add(
                    egui::Label::new(spans_to_job(std::slice::from_ref(s), size, bold_all, ui, cell_w))
                        .wrap_mode(egui::TextWrapMode::Wrap),
                );
            }
        }
    });
}

struct PreviewLayout {
    viewport_w: f32,
    outer_m: f32,
    #[cfg_attr(not(test), allow(dead_code))]
    paper_w: f32,
    pad_x: f32,
    inner_w: f32,
}

/// Tinh kich thuoc vung xem truoc theo che do rong trang ("compact" / "comfortable" / "full").
fn compute_preview_layout_mode(avail_w: f32, width_mode: &str) -> PreviewLayout {
    let viewport_w = (avail_w - 16.0).max(180.0);
    let max_paper = match width_mode {
        "compact" => 760.0,
        "comfortable" => 980.0,
        _ => viewport_w,
    };
    let base_paper = (viewport_w - 12.0).max(160.0).min(max_paper);
    let outer_m = ((viewport_w - base_paper) / 2.0).clamp(6.0, 400.0);
    let paper_w = (viewport_w - 2.0 * outer_m).max(160.0).min(viewport_w);
    let pad_x = (paper_w * 0.025).clamp(14.0, 28.0);
    let inner_w = (paper_w - 2.0 * pad_x).max(120.0);
    PreviewLayout {
        viewport_w,
        outer_m,
        paper_w,
        pad_x,
        inner_w,
    }
}

fn compute_preview_layout(avail_w: f32) -> PreviewLayout {
    let viewport_w = (avail_w - 16.0).max(180.0);
    let outer_m = (viewport_w * 0.014).clamp(6.0, 16.0);
    let paper_w = (viewport_w - 2.0 * outer_m).max(160.0).min(viewport_w);
    let pad_x = (paper_w * 0.025).clamp(14.0, 28.0);
    let inner_w = (paper_w - 2.0 * pad_x).max(120.0);
    PreviewLayout {
        viewport_w,
        outer_m,
        paper_w,
        pad_x,
        inner_w,
    }
}

fn est_char_px(ch: char, bold: bool, code: bool, zs: f32) -> f32 {
    if code {
        return 7.8 * zs;
    }
    let narrow = matches!(
        ch,
        'i' | 'l' | 'j' | 't' | 'f' | 'r' | '1' | '.' | ',' | ':' | ';' | '!' | '|' | '\'' | ' ' | '-' | '(' | ')'
    );
    let wide = ch.is_uppercase() || matches!(ch, 'M' | 'W' | 'm' | 'w' | 'Đ' | 'Ơ' | 'Ư' | 'Ô' | 'Â' | 'Ă' | 'Ê');
    if bold {
        if narrow {
            4.6 * zs
        } else if wide {
            9.6 * zs
        } else {
            7.7 * zs
        }
    } else if narrow {
        4.2 * zs
    } else if wide {
        8.8 * zs
    } else {
        7.0 * zs
    }
}

/// Do be rong (dong dai nhat, tu binh thuong dai nhat) cho mot o trong bang.
fn measure_table_cell(cell: &[Span], is_head: bool, zs: f32) -> (f32, f32) {
    let mut cur_line_w = 0.0_f32;
    let mut max_line_w = 0.0_f32;
    let mut cur_word_w = 0.0_f32;
    let mut cur_word_chars = 0_usize;
    let mut max_word_w = 0.0_f32;

    for s in cell {
        if s.image.is_some() {
            let iw = 80.0 * zs;
            cur_line_w += iw;
            max_word_w = max_word_w.max(iw);
            cur_word_w = 0.0;
            cur_word_chars = 0;
            continue;
        }
        if s.math.is_some() {
            let mw = (s.text.chars().count() as f32 * 7.2 * zs).clamp(26.0 * zs, 220.0 * zs);
            cur_line_w += mw;
            max_word_w = max_word_w.max(mw.min(140.0 * zs));
            cur_word_w = 0.0;
            cur_word_chars = 0;
            continue;
        }
        for ch in s.text.chars() {
            if ch == '\n' {
                max_line_w = max_line_w.max(cur_line_w);
                cur_line_w = 0.0;
                cur_word_w = 0.0;
                cur_word_chars = 0;
            } else if ch.is_whitespace() {
                cur_line_w += est_char_px(ch, is_head || s.strong, s.code, zs);
                cur_word_w = 0.0;
                cur_word_chars = 0;
            } else {
                let cw = est_char_px(ch, is_head || s.strong, s.code, zs);
                cur_line_w += cw;
                cur_word_chars += 1;
                cur_word_w += cw;
                if cur_word_chars <= 18 {
                    max_word_w = max_word_w.max(cur_word_w);
                }
            }
        }
    }
    max_line_w = max_line_w.max(cur_line_w);
    let pad = 10.0 * zs;
    let lw = if max_line_w > 0.0 { max_line_w + pad } else { 0.0 };
    let ww = if max_word_w > 0.0 { max_word_w + pad } else { 0.0 };
    (lw, ww)
}

const TBL_SPACING_X: f32 = 12.0;

/// Phan bo be rong cac cot sao cho tong do rong bang LUON bang dung be rong khung view (auto-resize, khong cuon ngang):
/// - Cot ngan (STT, Ma, Don vi...) giu gọn hop ly, cot noi dung dai nhan phan duong rong tuong xung.
/// - Thay doi kich thuoc ngang cua so -> tat ca cot tu co gian theo ti le de khop 100% khung view.
fn compute_table_col_widths(
    head: &[Vec<Span>],
    rows: &[Vec<Vec<Span>>],
    avail_w: f32,
    zs: f32,
) -> Vec<f32> {
    let ncols = head
        .len()
        .max(rows.iter().map(|r| r.len()).max().unwrap_or(1))
        .max(1);
    let inner_tbl_w = (avail_w - 14.0).max(60.0);
    let avail_cells = (inner_tbl_w - TBL_SPACING_X * (ncols as f32 - 1.0)).max(24.0 * ncols as f32);
    if ncols == 1 {
        return vec![avail_cells];
    }

    let mut raw_pref = vec![36.0 * zs; ncols];
    let mut word_floor = vec![36.0 * zs; ncols];

    for (c, cell) in head.iter().enumerate().take(ncols) {
        let (lw, ww) = measure_table_cell(cell, true, zs);
        raw_pref[c] = raw_pref[c].max(lw);
        word_floor[c] = word_floor[c].max(ww);
    }
    for row in rows {
        for (c, cell) in row.iter().enumerate().take(ncols) {
            let (lw, ww) = measure_table_cell(cell, false, zs);
            raw_pref[c] = raw_pref[c].max(lw);
            word_floor[c] = word_floor[c].max(ww);
        }
    }

    let short_floor = 90.0 * zs;
    let word_cap = 140.0 * zs;
    let min_w: Vec<f32> = (0..ncols)
        .map(|c| {
            let wf = word_floor[c].min(word_cap);
            if raw_pref[c] <= short_floor {
                raw_pref[c].max(36.0 * zs)
            } else {
                wf.max(short_floor).min(raw_pref[c])
            }
        })
        .collect();

    let sum_raw: f32 = raw_pref.iter().sum();
    if sum_raw <= avail_cells {
        let surplus = avail_cells - sum_raw;
        let weights: Vec<f32> = raw_pref.iter().map(|&w| w.powf(1.15)).collect();
        let wsum: f32 = weights.iter().sum();
        return (0..ncols)
            .map(|c| {
                if wsum > 0.0 {
                    raw_pref[c] + surplus * (weights[c] / wsum)
                } else {
                    avail_cells / ncols as f32
                }
            })
            .collect();
    }

    let max_col_pref = (avail_cells * 0.72).max(320.0 * zs);
    let mut pref: Vec<f32> = raw_pref.iter().map(|&w| w.min(max_col_pref)).collect();
    let sum_pref: f32 = pref.iter().sum();
    if sum_pref <= avail_cells {
        let surplus = avail_cells - sum_pref;
        let extra_need: f32 = (0..ncols).map(|c| (raw_pref[c] - pref[c]).max(0.0)).sum();
        if extra_need > 0.0 {
            for c in 0..ncols {
                let want = (raw_pref[c] - pref[c]).max(0.0);
                pref[c] += surplus * (want / extra_need);
            }
        } else {
            let psum: f32 = pref.iter().sum();
            for c in 0..ncols {
                pref[c] += surplus * (pref[c] / psum.max(1.0));
            }
        }
        return pref;
    }

    let sum_min: f32 = min_w.iter().sum();
    if sum_min <= avail_cells {
        let budget = avail_cells - sum_min;
        let total_want: f32 = (0..ncols).map(|c| (pref[c] - min_w[c]).max(0.0)).sum();
        return (0..ncols)
            .map(|c| {
                if total_want > 0.0 {
                    let want = (pref[c] - min_w[c]).max(0.0);
                    min_w[c] + budget * (want / total_want)
                } else {
                    avail_cells * (min_w[c] / sum_min.max(1.0))
                }
            })
            .collect();
    }

    // Nhieu cot tren cua so hep: chia ti le theo min_w de tong van khop dung be rong view, khong cuon ngang
    min_w
        .iter()
        .map(|&m| avail_cells * (m / sum_min.max(1.0)))
        .collect()
}

fn render_blocks(
    ui: &mut egui::Ui,
    blocks: &[Block],
    doc_dir: &Path,
    actions: &mut Vec<PreviewAction>,
    id_seed: &mut u64,
    cache: &mut ImgCache,
    zs: f32,
    in_list: bool,
) {
    let block_w = ui.available_width().max(60.0);
    for block in blocks {
        ui.allocate_ui_with_layout(
            egui::vec2(block_w, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_width(block_w);
                ui.set_max_width(block_w);
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
        match block {
            Block::Paragraph(spans) => {
                render_spans(ui, spans, 15.0 * zs, false, doc_dir, actions, id_seed, cache, false, zs);
                ui.add_space(if in_list { 1.0 } else { 8.0 });
            }
            Block::Heading(level, spans, off) => {
                let size = match level {
                    1 => 28.0,
                    2 => 22.5,
                    3 => 18.5,
                    4 => 16.5,
                    5 => 15.2,
                    _ => 14.5,
                };
                ui.add_space(if *level == 1 { 10.0 } else if *level == 2 { 16.0 } else { 10.0 });
                let top_y = ui.cursor().min.y;
                // Ghi nhan toa do Y cua tieu de de tu sang muc luc khi cuon
                ui.ctx().data_mut(|d| {
                    let mut hs = d.get_temp::<Vec<(usize, f32)>>(egui::Id::new("preview-heading-ys")).unwrap_or_default();
                    hs.push((*off, top_y));
                    d.insert_temp(egui::Id::new("preview-heading-ys"), hs);
                });
                let tgt: Option<usize> = ui.ctx().data(|d| d.get_temp(egui::Id::new("preview-scroll-target")));
                if tgt == Some(*off) {
                    ui.scroll_to_rect(
                        egui::Rect::from_min_size(egui::pos2(ui.min_rect().left(), top_y - 8.0), egui::vec2(10.0, 30.0)),
                        Some(egui::Align::TOP),
                    );
                    ui.ctx().data_mut(|d| d.remove::<usize>(egui::Id::new("preview-scroll-target")));
                }
                render_spans(ui, spans, size * zs, true, doc_dir, actions, id_seed, cache, false, zs);
                if *level <= 2 {
                    let pal = ui_tokens::palette(ui.visuals().dark_mode, is_sepia());
                    let rule_col = if *level == 1 { pal.hairline_strong } else { pal.hairline };
                    ui_tokens::soft_rule(ui, rule_col, 3.0);
                } else {
                    ui.add_space(3.0);
                }
            }
            Block::Code(info, text) => {
                *id_seed += 1;
                let cid = *id_seed;
                let code_wrap = ui
                    .ctx()
                    .data(|d| d.get_temp::<HashSet<u64>>(egui::Id::new("md-code-wrap-overrides")))
                    .map_or(false, |s| s.contains(&cid));
                let dark = ui.visuals().dark_mode;
                let sepia = is_sepia();
                let pal = ui_tokens::palette(dark, sepia);
                let ac = accent(dark);
                let copied_id = egui::Id::new(("code-copied-at", cid));
                let copied_at: Option<f64> = ui.ctx().data(|d| d.get_temp(copied_id));
                let now = ui.input(|i| i.time);
                let just_copied = copied_at.map_or(false, |t| now - t < 1.6);
                if just_copied {
                    ui.ctx().request_repaint_after(Duration::from_millis(200));
                }
                egui::Frame::default()
                    .fill(pal.code_bg)
                    .stroke(egui::Stroke::new(1.0_f32, pal.hairline))
                    .inner_margin(egui::Margin::same(0.0))
                    .rounding(egui::Rounding::same(10.0))
                    .show(ui, |ui| {
                        let cw = ui.available_width().max(60.0);
                        ui.set_min_width(cw);
                        ui.set_max_width(cw);
                        // Thanh tieu de mong ben trong the ma nguon (kieu Fragma-UI)
                        egui::Frame::default()
                            .fill(pal.code_header)
                            .rounding(egui::Rounding { nw: 9.0, ne: 9.0, sw: 0.0, se: 0.0 })
                            .inner_margin(egui::Margin::symmetric(12.0, 6.0))
                            .show(ui, |ui| {
                                ui.set_min_width((cw - 24.0).max(40.0));
                                ui.horizontal(|ui| {
                                    let lbl = if info.is_empty() { "CODE".to_string() } else { info.to_uppercase() };
                                    ui_tokens::badge_pill(ui, &lbl, pal.ink_muted, pal.surface_muted, Some(pal.hairline));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        let copy_lbl = if just_copied { "Đã chép ✓" } else { "Sao chép" };
                                        let copy_col = if just_copied {
                                            if dark { ui_tokens::STATUS_SAVED_DARK } else { ui_tokens::STATUS_SAVED_LIGHT }
                                        } else {
                                            ac
                                        };
                                        if ui_tokens::ghost_pill_btn(
                                            ui,
                                            copy_lbl,
                                            "Sao chép toàn bộ khối mã",
                                            just_copied,
                                            copy_col,
                                            dark,
                                            sepia,
                                        )
                                        .clicked()
                                        {
                                            ui.ctx().copy_text(text.trim_end_matches('\n').to_string());
                                            ui.ctx().data_mut(|d| d.insert_temp(copied_id, now));
                                        }
                                        let wlbl = if code_wrap { "Ngắt dòng: Bật" } else { "Ngắt dòng" };
                                        if ui_tokens::ghost_pill_btn(
                                            ui,
                                            wlbl,
                                            "Bật/tắt tự xuống dòng trong khối mã này",
                                            code_wrap,
                                            ac,
                                            dark,
                                            sepia,
                                        )
                                        .clicked()
                                        {
                                            ui.ctx().data_mut(|d| {
                                                let mut v = d.get_temp::<Vec<u64>>(egui::Id::new("md-code-wrap-req")).unwrap_or_default();
                                                v.push(cid);
                                                d.insert_temp(egui::Id::new("md-code-wrap-req"), v);
                                            });
                                        }
                                    });
                                });
                            });
                        let r = ui.available_rect_before_wrap();
                        ui.painter().line_segment(
                            [egui::pos2(r.left(), r.top()), egui::pos2(r.right(), r.top())],
                            egui::Stroke::new(1.0_f32, pal.hairline),
                        );
                        egui::Frame::default()
                            .inner_margin(egui::Margin::symmetric(14.0, 11.0))
                            .show(ui, |ui| {
                                let inner_cw = (cw - 28.0).max(40.0);
                                ui.set_min_width(inner_cw);
                                ui.set_max_width(inner_cw);
                                let trimmed = text.trim_end_matches('\n').to_string();
                                let mut job = syntax::highlight_to_job(&trimmed, info, 13.0 * zs, dark, sepia);
                                job.wrap.break_anywhere = false;
                                if code_wrap {
                                    ui.add(egui::Label::new(job).wrap_mode(egui::TextWrapMode::Wrap));
                                } else {
                                    job.wrap.max_width = f32::INFINITY;
                                    egui::ScrollArea::horizontal()
                                        .id_salt(("code-hscroll", cid))
                                        .max_width(inner_cw)
                                        .auto_shrink([false, true])
                                        .show(ui, |ui| {
                                            ui.add(egui::Label::new(job).wrap_mode(egui::TextWrapMode::Extend));
                                        });
                                }
                            });
                    });
                ui.add_space(10.0);
            }
            Block::List { ordered, items } => {
                for (i, item) in items.iter().enumerate() {
                    let task_checked = match item.first() {
                        Some(Block::Paragraph(sp)) => sp.first().and_then(|x| {
                            if x.text.starts_with('\u{2611}') { Some(true) }
                            else if x.text.starts_with('\u{2610}') { Some(false) }
                            else { None }
                        }),
                        _ => None,
                    };
                    let is_task = task_checked.is_some();
                    let marker = if is_task {
                        String::new()
                    } else if *ordered {
                        format!("{}.", i + 1)
                    } else {
                        "\u{2022}".to_string()
                    };
                    let mut task_idx_now = 0usize;
                    if let Some(_) = task_checked {
                        task_idx_now = ui.ctx().data_mut(|d| {
                            let cur = d.get_temp::<usize>(egui::Id::new("md-task-counter")).unwrap_or(0);
                            d.insert_temp(egui::Id::new("md-task-counter"), cur + 1);
                            cur
                        });
                    }
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        if let Some(mut checked) = task_checked {
                            let before = checked;
                            ui.add_space(2.0);
                            if ui.checkbox(&mut checked, "").on_hover_text("Bấm để đánh dấu / bỏ đánh dấu").changed() && checked != before {
                                actions.push(PreviewAction::ToggleTask(task_idx_now));
                            }
                            ui.vertical(|ui| {
                                let rem_w = ui.available_width().max(40.0);
                                ui.set_width(rem_w);
                                ui.set_max_width(rem_w);
                                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                                // Cat bo ky tu unicode checkbox o dau doan dau tien
                                let mut stripped = item.clone();
                                if let Some(Block::Paragraph(sp)) = stripped.first_mut() {
                                    if let Some(first) = sp.first_mut() {
                                        let s = first.text.trim_start_matches(['\u{2611}', '\u{2610}']).trim_start();
                                        first.text = s.to_string();
                                    }
                                }
                                render_blocks(ui, &stripped, doc_dir, actions, id_seed, cache, zs, true);
                            });
                        } else {
                            // cot ky hieu rong co dinh, canh phai: so 1. .. 10. thang hang
                            let mw = (if *ordered { 28.0 } else { 18.0 }) * zs;
                            ui.allocate_ui_with_layout(
                                egui::vec2(mw, 18.0 * zs),
                                egui::Layout::right_to_left(egui::Align::Min),
                                |ui| {
                                    ui.label(
                                        RichText::new(marker)
                                            .size(15.0 * zs)
                                            .color(ui.visuals().text_color()),
                                    );
                                },
                            );
                            ui.vertical(|ui| {
                                let rem_w = ui.available_width().max(40.0);
                                ui.set_width(rem_w);
                                ui.set_max_width(rem_w);
                                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                                render_blocks(ui, item, doc_dir, actions, id_seed, cache, zs, true);
                            });
                        }
                    });
                }
                ui.add_space(4.0);
            }
            Block::Quote(inner) => {
                if let Some((kind, body)) = workspace::split_callout_blocks(inner) {
                    let dark = ui.visuals().dark_mode;
                    let (bar, bg) = match (kind, dark) {
                        (workspace::CalloutKind::Note, false) => (rgb(37, 99, 235), egui::Color32::from_rgba_unmultiplied(37, 99, 235, 18)),
                        (workspace::CalloutKind::Tip, false) => (rgb(5, 150, 105), egui::Color32::from_rgba_unmultiplied(5, 150, 105, 18)),
                        (workspace::CalloutKind::Important, false) => (rgb(124, 58, 237), egui::Color32::from_rgba_unmultiplied(124, 58, 237, 18)),
                        (workspace::CalloutKind::Warning, false) => (rgb(217, 119, 6), egui::Color32::from_rgba_unmultiplied(217, 119, 6, 22)),
                        (workspace::CalloutKind::Caution, false) => (rgb(220, 38, 38), egui::Color32::from_rgba_unmultiplied(220, 38, 38, 20)),
                        (workspace::CalloutKind::Note, true) => (rgb(96, 165, 250), egui::Color32::from_rgba_unmultiplied(96, 165, 250, 28)),
                        (workspace::CalloutKind::Tip, true) => (rgb(52, 211, 153), egui::Color32::from_rgba_unmultiplied(52, 211, 153, 28)),
                        (workspace::CalloutKind::Important, true) => (rgb(167, 139, 250), egui::Color32::from_rgba_unmultiplied(167, 139, 250, 28)),
                        (workspace::CalloutKind::Warning, true) => (rgb(251, 191, 36), egui::Color32::from_rgba_unmultiplied(251, 191, 36, 28)),
                        (workspace::CalloutKind::Caution, true) => (rgb(248, 113, 113), egui::Color32::from_rgba_unmultiplied(248, 113, 113, 28)),
                    };
                    let out = egui::Frame::default()
                        .fill(bg)
                        .stroke(egui::Stroke::new(1.0_f32, bar.gamma_multiply(if dark { 0.30 } else { 0.22 })))
                        .rounding(egui::Rounding { nw: 2.0, sw: 2.0, ne: 10.0, se: 10.0 })
                        .inner_margin(egui::Margin { left: 16.0, right: 14.0, top: 10.0, bottom: 9.0 })
                        .show(ui, |ui| {
                            let qw = (ui.available_width() - 8.0).max(40.0);
                            ui.set_width(qw);
                            ui.set_max_width(qw);
                            ui.label(RichText::new(format!("{}  {}", kind.icon(), kind.label())).size(12.8 * zs).strong().color(bar));
                            ui.add_space(4.0);
                            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                            render_blocks(ui, &body, doc_dir, actions, id_seed, cache, zs, false);
                        });
                    let r = out.response.rect;
                    ui.painter().rect_filled(
                        egui::Rect::from_min_size(r.left_top(), egui::vec2(4.0, r.height())),
                        2.0,
                        bar,
                    );
                    ui.add_space(10.0);
                } else {
                    let out = egui::Frame::default()
                        .inner_margin(egui::Margin { left: 16.0, right: 6.0, top: 2.0, bottom: 0.0 })
                        .show(ui, |ui| {
                            let qw = ui.available_width().max(40.0);
                            ui.set_width(qw);
                            ui.set_max_width(qw);
                            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                            render_blocks(ui, inner, doc_dir, actions, id_seed, cache, zs, false);
                        });
                    let r = out.response.rect;
                    // vach trai cao bang toan bo khoi trich dan (khong co dinh 18px)
                    ui.painter().rect_filled(
                        egui::Rect::from_min_size(r.left_top() + egui::vec2(2.0, 2.0), egui::vec2(3.5, (r.height() - 4.0).max(6.0))),
                        2.0,
                        Color32::from_gray(150),
                    );
                }
            }
            Block::Table { head, rows, aligns } => {
                let ncols = head
                    .len()
                    .max(rows.iter().map(|r| r.len()).max().unwrap_or(1))
                    .max(1);
                let inner_tbl_w = (block_w - 14.0).max(60.0);
                let col_widths = compute_table_col_widths(head, rows, block_w, zs);
                let layout_of = |c: usize| match aligns.get(c) {
                    Some(Align::Right) => egui::Layout::top_down(egui::Align::Max),
                    Some(Align::Center) => egui::Layout::top_down(egui::Align::Center),
                    _ => egui::Layout::top_down(egui::Align::Min),
                };
                let pal = ui_tokens::palette(ui.visuals().dark_mode, is_sepia());
                egui::Frame::default()
                    .stroke(egui::Stroke::new(1.0_f32, pal.hairline))
                    .rounding(egui::Rounding::same(10.0))
                    .inner_margin(egui::Margin::symmetric(6.0, 8.0))
                    .show(ui, |ui| {
                        ui.set_width(inner_tbl_w);
                        ui.set_max_width(inner_tbl_w);
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                        ui.spacing_mut().item_spacing.y = 5.0;

                        let mut draw_row = |ui: &mut egui::Ui,
                                        cells: &[Vec<Span>],
                                        is_head: bool,
                                        striped: bool,
                                        id_seed: &mut u64| {
                            let bg_idx = (is_head || striped).then(|| ui.painter().add(egui::Shape::Noop));
                            let row_resp = ui.allocate_ui_with_layout(
                                egui::vec2(inner_tbl_w, 0.0),
                                egui::Layout::left_to_right(egui::Align::Min),
                                |ui| {
                                    ui.spacing_mut().item_spacing.x = TBL_SPACING_X;
                                    for c in 0..ncols {
                                        let cw = col_widths[c];
                                        ui.allocate_ui_with_layout(
                                            egui::vec2(cw, 0.0),
                                            layout_of(c),
                                            |ui| {
                                                ui.set_width(cw);
                                                ui.set_max_width(cw);
                                                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                                                if let Some(cell) = cells.get(c) {
                                                    render_spans(
                                                        ui,
                                                        cell,
                                                        13.8 * zs,
                                                        is_head,
                                                        doc_dir,
                                                        actions,
                                                        id_seed,
                                                        cache,
                                                        true,
                                                        zs,
                                                    );
                                                }
                                            },
                                        );
                                    }
                                },
                            );
                            if let Some(idx) = bg_idx {
                                let r = row_resp.response.rect.expand2(egui::vec2(2.0, if is_head { 2.5 } else { 1.0 }));
                                let fill_col = if is_head {
                                    pal.surface_muted
                                } else if ui.visuals().dark_mode {
                                    egui::Color32::from_rgba_unmultiplied(255, 255, 255, 8)
                                } else if is_sepia() {
                                    egui::Color32::from_rgba_unmultiplied(120, 88, 44, 12)
                                } else {
                                    egui::Color32::from_rgba_unmultiplied(15, 23, 42, 7)
                                };
                                ui.painter().set(
                                    idx,
                                    egui::Shape::rect_filled(r, egui::Rounding::same(if is_head { 6.0 } else { 4.0 }), fill_col),
                                );
                            }
                        };

                        if !head.is_empty() {
                            draw_row(ui, head, true, false, id_seed);
                            ui_tokens::soft_rule(ui, pal.hairline_strong, 2.0);
                        }
                        for (r_idx, row) in rows.iter().enumerate() {
                            draw_row(ui, row, false, r_idx % 2 == 1, id_seed);
                        }
                    });
                ui.add_space(10.0);
            }
            Block::Rule => {
                let pal = ui_tokens::palette(ui.visuals().dark_mode, is_sepia());
                ui_tokens::soft_rule(ui, pal.hairline, 8.0);
            }
            Block::Html(text) => {
                // khoi HTML: hien noi dung that (chu, <br>, <img>) thay vi ma nguon
                let spans = media::html_to_spans(text);
                if spans.is_empty() {
                    return;
                }
                render_spans(ui, &spans, 15.0 * zs, false, doc_dir, actions, id_seed, cache, false, zs);
                ui.add_space(6.0);
            }
        }
            },
        );
    }
}

// ----------------------------------------------------- editor highlighting
fn editor_layouter(ui: &egui::Ui, text: &str, wrap_width: f32) -> Arc<egui::Galley> {
    let dark = ui.visuals().dark_mode;
    let normal = ui.visuals().text_color();
    let heading_c = if dark { Color32::from_rgb(121, 192, 255) } else { Color32::from_rgb(29, 78, 216) };
    let code_c = if dark { Color32::from_rgb(165, 214, 255) } else { Color32::from_rgb(180, 83, 9) };
    let math_c = if dark { Color32::from_rgb(110, 231, 183) } else { Color32::from_rgb(4, 120, 87) };
    let tbl_c = if dark { Color32::from_rgb(196, 181, 253) } else { Color32::from_rgb(109, 40, 217) };
    let mut job = LayoutJob::default();
    let do_wrap = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(egui::Id::new("md-editor-wrap")))
        .unwrap_or(true);
    job.wrap.max_width = if do_wrap { wrap_width.max(120.0) } else { f32::INFINITY };
    let fsize = ui
        .ctx()
        .data(|d| d.get_temp::<f32>(egui::Id::new("md-editor-font")))
        .unwrap_or(13.5);
    let font = FontId::monospace(fsize);
    let mut in_fence = false;
    let mut in_math = false;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_start();
        let is_fence = trimmed.starts_with("```");
        let is_math_fence = trimmed.starts_with("$$");
        let color = if in_fence || is_fence {
            code_c
        } else if in_math || is_math_fence {
            math_c
        } else if trimmed.starts_with('#') {
            heading_c
        } else if trimmed.starts_with('>') {
            ui.visuals().weak_text_color()
        } else if trimmed.starts_with('|') {
            tbl_c
        } else {
            normal
        };
        job.append(line, 0.0, TextFormat { font_id: font.clone(), color, ..Default::default() });
        if is_fence {
            in_fence = !in_fence;
        } else if is_math_fence && trimmed.trim_end().len() == 2 {
            in_math = !in_math;
        }
    }
    if text.is_empty() {
        job.append("", 0.0, TextFormat { font_id: font, color: normal, ..Default::default() });
    }
    ui.fonts(|f| f.layout_job(job))
}

/// Vach ngan doc co chieu cao co dinh (ui.separator trong hang tu xuong dong
/// bi keo cao bat thuong).
fn vsep(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(1.0, 20.0), egui::Sense::hover());
    ui.painter().line_segment(
        [rect.center_top(), rect.center_bottom()],
        ui.visuals().widgets.noninteractive.bg_stroke,
    );
}

// ---------------------------------------------------------------- document
const MAX_UNDO: usize = 100;
const MAX_CLOSED: usize = 30;

struct Doc {
    id: u64,
    path: Option<PathBuf>,
    text: String,
    saved_text: String,
    enc: Enc,
    mtime: Option<SystemTime>,
    ast: Vec<Block>,
    toc: Vec<TocEntry>,
    ast_hash: u64,
    cursor_char: usize,
    sel_start: usize,
    sel_end: usize,
    // ---- v0.8.0: Undo/Redo nhieu buoc + tuy chon rieng tung khoi ----
    undo_stack: Vec<String>,
    redo_stack: Vec<String>,
    last_snap_text: String,
    last_snap_time: Instant,
    math_overrides: HashSet<u64>,
    code_wrap_overrides: HashSet<u64>,
    pinned: bool,
}

impl Doc {
    fn dirty(&self) -> bool {
        self.text != self.saved_text
    }
    fn push_undo(&mut self) {
        if self.text != self.last_snap_text {
            self.undo_stack.push(self.last_snap_text.clone());
            if self.undo_stack.len() > MAX_UNDO {
                self.undo_stack.remove(0);
            }
            self.redo_stack.clear();
            self.last_snap_text = self.text.clone();
            self.last_snap_time = Instant::now();
        }
    }
    fn maybe_snapshot_typing(&mut self) {
        if self.text != self.last_snap_text && self.last_snap_time.elapsed() >= Duration::from_millis(650) {
            self.push_undo();
        }
    }
    fn undo(&mut self) -> bool {
        if self.text != self.last_snap_text {
            self.push_undo();
        }
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(self.text.clone());
            self.text = prev.clone();
            self.last_snap_text = prev;
            self.last_snap_time = Instant::now();
            self.math_overrides.clear();
            true
        } else {
            false
        }
    }
    fn redo(&mut self) -> bool {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.text.clone());
            self.text = next.clone();
            self.last_snap_text = next;
            self.last_snap_time = Instant::now();
            self.math_overrides.clear();
            true
        } else {
            false
        }
    }
    #[allow(dead_code)]
    fn title(&self) -> String {
        let base = match &self.path {
            Some(p) => p
                .file_name()
                .map(|f| f.to_string_lossy().into_owned())
                .unwrap_or_else(|| "tai-lieu.md".into()),
            None => "Tài liệu mới".into(),
        };
        if self.dirty() {
            format!("\u{25CF} {base}")
        } else {
            base
        }
    }
    fn refresh_ast(&mut self) {
        let h = hash_text(&self.text);
        if h != self.ast_hash {
            self.ast_hash = h;
            self.ast = parse_markdown(&self.text);
            self.toc = Vec::new();
            toc_of(&self.ast, &mut self.toc);
        }
    }
    fn load_from(path: &Path) -> std::io::Result<Doc> {
        let raw = std::fs::read(path)?;
        let (text, enc) = decode_bytes(&raw);
        let mtime = std::fs::metadata(path).and_then(|m| m.modified()).ok();
        Ok(Doc {
            id: 0,
            path: Some(path.to_path_buf()),
            saved_text: text.clone(),
            last_snap_text: text.clone(),
            text,
            enc,
            mtime,
            ast: Vec::new(),
            toc: Vec::new(),
            ast_hash: 0,
            cursor_char: 0,
            sel_start: 0,
            sel_end: 0,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_snap_time: Instant::now(),
            math_overrides: HashSet::new(),
            code_wrap_overrides: HashSet::new(),
            pinned: false,
        })
    }
}

// ------------------------------------------------------------------ session
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
struct FileViewState {
    #[serde(default = "default_view_str")]
    view: String,      // "edit" | "preview" | "split"
    #[serde(default = "default_math_mode")]
    math_mode: String, // "mathtype" | "latex"
}

impl Default for FileViewState {
    fn default() -> Self {
        Self {
            view: default_view_str(),
            math_mode: default_math_mode(),
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Default)]
struct Session {
    files: Vec<String>,
    #[serde(default)]
    active_file: Option<String>,
    #[serde(default)]
    closed: Vec<String>,
    #[serde(default)]
    per_file_state: HashMap<String, FileViewState>,
    dark: bool,
    #[serde(default)]
    theme_mode: String, // "" | "light" | "sepia" | "dark"
    #[serde(default = "default_reading_font")]
    reading_font: String, // "sans" | "segoe" | "serif"
    #[serde(default = "default_page_width")]
    page_width: String, // "compact" | "comfortable" | "full"
    #[serde(default = "default_math_mode")]
    math_mode: String, // "mathtype" | "latex"
    #[serde(default = "default_true")]
    restore: bool,
    #[serde(default = "default_zoom")]
    zoom: f32,
    #[serde(default)]
    recent: Vec<String>,
    #[serde(default)]
    autosave: bool,
    #[serde(default)]
    accent: u8,
    #[serde(default = "default_true")]
    word_wrap: bool,
    #[serde(default = "default_true")]
    sync_scroll: bool,
    #[serde(default = "default_true")]
    show_toc: bool,
    #[serde(default)]
    sidebar_tab: u8,
    #[serde(default = "default_true")]
    ribbon_open: bool,
    #[serde(default)]
    toc_width: f32,
    #[serde(default)]
    split_width: f32,
    #[serde(default)]
    window_size: Option<[f32; 2]>,
    #[serde(default)]
    window_pos: Option<[f32; 2]>,
    #[serde(default)]
    pinned_files: Vec<String>,
    #[serde(default = "default_true")]
    smart_edit: bool,
    #[serde(default)]
    docx_opts: docx::DocxOpts,
}

fn default_zoom() -> f32 {
    1.0
}

fn default_true() -> bool {
    true
}

fn default_view_str() -> String {
    "preview".to_string()
}

fn default_reading_font() -> String {
    "sans".to_string()
}

fn default_page_width() -> String {
    "comfortable".to_string()
}

fn default_math_mode() -> String {
    "mathtype".to_string()
}

fn norm_path_key(p: &Path) -> String {
    p.canonicalize()
        .unwrap_or_else(|_| p.to_path_buf())
        .to_string_lossy()
        .replace('\\', "/")
        .to_lowercase()
}

fn session_path() -> PathBuf {
    config_dir().join("session.json")
}

fn load_session() -> Session {
    std::fs::read_to_string(session_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(Session {
            files: vec![],
            active_file: None,
            closed: vec![],
            per_file_state: HashMap::new(),
            dark: false,
            theme_mode: "light".into(),
            reading_font: default_reading_font(),
            page_width: default_page_width(),
            math_mode: default_math_mode(),
            restore: true,
            zoom: 1.0,
            recent: vec![],
            autosave: false,
            accent: 0,
            word_wrap: true,
            sync_scroll: true,
            show_toc: true,
            sidebar_tab: 0,
            ribbon_open: true,
            toc_width: 0.0,
            split_width: 0.0,
            window_size: None,
            window_pos: None,
            pinned_files: vec![],
            smart_edit: true,
            docx_opts: docx::DocxOpts::report_vn(),
        })
}

fn save_session(s: &Session) {
    let dir = config_dir();
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(txt) = serde_json::to_string_pretty(s) {
        let _ = std::fs::write(session_path(), txt);
    }
}

// ---------------------------------------------------------------------- app
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NavAction {
    Top,
    Bottom,
    PageUp,
    PageDown,
}

fn classify_nav_key(
    key: egui::Key,
    shift: bool,
    ctrl: bool,
    alt: bool,
    editor_focused: bool,
) -> Option<NavAction> {
    if alt {
        return None;
    }
    match key {
        egui::Key::PageUp if shift && !ctrl => Some(NavAction::Top),
        egui::Key::PageDown if shift && !ctrl => Some(NavAction::Bottom),
        egui::Key::PageUp if !shift && !ctrl => Some(NavAction::PageUp),
        egui::Key::PageDown if !shift && !ctrl => Some(NavAction::PageDown),
        egui::Key::Home if !editor_focused && !shift => Some(NavAction::Top),
        egui::Key::End if !editor_focused && !shift => Some(NavAction::Bottom),
        _ => None,
    }
}

fn detect_nav_action(ctx: &egui::Context, editor_focused: bool, suppress: bool) -> Option<NavAction> {
    if suppress {
        return None;
    }
    ctx.input(|i| {
        for ev in &i.events {
            if let egui::Event::Key { key, pressed: true, modifiers, .. } = ev {
                let shift = modifiers.shift || i.modifiers.shift;
                let ctrl = modifiers.ctrl || i.modifiers.ctrl;
                let alt = modifiers.alt || i.modifiers.alt;
                if let Some(act) = classify_nav_key(*key, shift, ctrl, alt, editor_focused) {
                    return Some(act);
                }
            }
        }
        None
    })
}

pub(crate) fn compute_scroll_target_y(
    action: NavAction,
    cur_y: f32,
    max_scroll_y: f32,
    view_h: f32,
    overlap: f32,
) -> f32 {
    let max_y = max_scroll_y.max(0.0);
    let step = (view_h - overlap).max(view_h * 0.85).max(60.0);
    match action {
        NavAction::Top => 0.0,
        NavAction::Bottom => max_y,
        NavAction::PageUp => (cur_y - step).clamp(0.0, max_y),
        NavAction::PageDown => (cur_y + step).clamp(0.0, max_y),
    }
}

fn compute_editor_nav_target(
    action: NavAction,
    cur_y: f32,
    max_scroll_y: f32,
    view_h: f32,
    row_h: f32,
    galley: &egui::Galley,
    cursor_range: Option<egui::text::CursorRange>,
    total_chars: usize,
) -> (f32, usize) {
    let max_y = max_scroll_y.max(0.0);
    let page_step = (view_h - row_h * 2.0).max(row_h * 3.0).max(60.0);
    match action {
        NavAction::Top => (0.0, 0),
        NavAction::Bottom => (max_y, total_chars),
        NavAction::PageUp => {
            if cur_y <= 0.5 {
                (0.0, 0)
            } else {
                let ny = (cur_y - page_step).max(0.0);
                let cur_pos = cursor_range
                    .map(|cr| galley.pos_from_cursor(&cr.primary).min.to_vec2())
                    .unwrap_or(egui::Vec2::ZERO);
                let rel_y = (cur_pos.y - cur_y).clamp(0.0, (view_h - row_h).max(0.0));
                let idx = galley
                    .cursor_from_pos(egui::vec2(cur_pos.x, ny + rel_y))
                    .ccursor
                    .index
                    .min(total_chars);
                (ny, idx)
            }
        }
        NavAction::PageDown => {
            if cur_y >= max_y - 0.5 {
                (max_y, total_chars)
            } else {
                let ny = (cur_y + page_step).min(max_y);
                let cur_pos = cursor_range
                    .map(|cr| galley.pos_from_cursor(&cr.primary).min.to_vec2())
                    .unwrap_or(egui::Vec2::ZERO);
                let rel_y = (cur_pos.y - cur_y).clamp(0.0, (view_h - row_h).max(0.0));
                let idx = galley
                    .cursor_from_pos(egui::vec2(cur_pos.x, ny + rel_y))
                    .ccursor
                    .index
                    .min(total_chars);
                (ny, idx)
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum ViewMode {
    Edit,
    Preview,
    Split,
}

impl ViewMode {
    fn as_str(self) -> &'static str {
        match self {
            ViewMode::Edit => "edit",
            ViewMode::Preview => "preview",
            ViewMode::Split => "split",
        }
    }
    fn from_str(s: &str) -> ViewMode {
        match s {
            "edit" => ViewMode::Edit,
            "split" => ViewMode::Split,
            _ => ViewMode::Preview,
        }
    }
}

enum CloseReq {
    Tab(usize),
    Exit,
}

struct App {
    docs: Vec<Doc>,
    active: usize,
    next_id: u64,
    dark: bool,
    theme_mode: u8, // 0 = light, 1 = sepia, 2 = dark
    reading_font: String,
    page_width: String,
    math_mode_latex: bool,
    default_math_latex: bool,
    per_file_state: HashMap<String, FileViewState>,
    view: ViewMode,
    show_toc: bool,
    toc_collapsed: HashSet<usize>,
    toc_all_collapsed: bool,
    active_toc_off: Option<usize>,
    find_open: bool,
    find_text: String,
    replace_text: String,
    zoom: f32,
    prev_layout: (u8, bool, bool, bool, egui::Rect),
    img_cache: std::collections::HashMap<PathBuf, Option<egui::TextureHandle>>,
    find_goto: Option<(u64, usize, usize)>, // doc_id, from_char, to_char
    toc_goto: Option<(u64, usize)>,         // doc_id, char_offset
    status: String,
    ipc_rx: Option<Receiver<IpcMsg>>,
    close_req: Option<CloseReq>,
    allow_exit: bool,
    last_mtime_check: Instant,
    untitled_no: usize,
    // ---- v0.5: ribbon, tep gan day, hop thoai, tu dong luu ----
    ribbon: features::RibbonTab,
    ribbon_open: bool,
    recent: Vec<String>,
    closed: Vec<PathBuf>,
    dialog: Option<features::Dialog>,
    fx_opts: fixer::Opts,
    fx_changes: Vec<fixer::Change>,
    fx_dirty: bool,
    fx_undo: Option<(u64, String)>,
    fx_hint: String,
    fm_result: Option<(usize, Vec<fixer::Issue>)>,
    autosave: bool,
    last_autosave: Instant,
    fullscreen: bool,
    // ---- v0.7: soft wrap, zen mode, bang lenh nhanh, loc muc luc ----
    word_wrap: bool,
    zen_mode: bool,
    cmd_open: bool,
    cmd_just_opened: bool,
    cmd_query: String,
    cmd_idx: usize,
    toc_filter: String,
    sidebar_tab: u8,
    // ---- v0.7.3: cuon dong bo 2 chieu ----
    sync_scroll: bool,
    ed_last_y: f32,
    pv_last_y: f32,
    ed_max_y: f32,
    pv_max_y: f32,
    ed_scrollable_y: f32,
    pv_scrollable_y: f32,
    start_last_y: f32,
    start_scrollable_y: f32,
    pending_ed_y: Option<f32>,
    pending_ed_ratio: Option<f32>,
    pending_pv_ratio: Option<f32>,
    // ---- v0.8.0: nho kich thuoc / vi tri cua so & do rong cot ----
    toc_width: f32,
    split_width: f32,
    window_size: Option<[f32; 2]>,
    window_pos: Option<[f32; 2]>,
    // ---- v0.9.0: soan thao thong minh, cay thu muc, lightbox, ghim tab, doi ten ----
    smart_edit: bool,
    tree_expanded: HashSet<PathBuf>,
    folder_query: String,
    lightbox: Option<(String, String, f32)>, // (dest, alt, zoom)
    rename_req: Option<(usize, String)>,     // (tab_idx, new_name)
    sym_tab: u8,
    pinned_keys: HashSet<String>,
    // ---- v1.0.0: Hop thoai tuy chon xuat Word & Xuat hang loat ----
    docx_opts: docx::DocxOpts,
    docx_dlg_open: bool,
    batch_open: bool,
    batch_cfg: export::BatchConfig,
    batch_report: Vec<String>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>, initial_files: Vec<PathBuf>, session: &Session) -> Self {
        let _ = EGCTX.set(cc.egui_ctx.clone());
        install_fonts(&cc.egui_ctx);
        let init_theme_mode: u8 = match std::env::var("MDT_DARK").as_deref() {
            Ok("1") => 2,
            Ok("0") => 0,
            Ok("sepia") => 1,
            _ => match session.theme_mode.as_str() {
                "sepia" => 1,
                "dark" => 2,
                "light" => 0,
                _ => if session.dark { 2 } else { 0 },
            },
        };
        let dark_now = init_theme_mode == 2;
        set_theme_mode(init_theme_mode);
        let def_math_latex = session.math_mode == "latex";
        let closed_init: Vec<PathBuf> = session.closed.iter().map(PathBuf::from).take(MAX_CLOSED).collect();
        // zoom chi ap dung cho vung noi dung (editor + preview), khong dung set_zoom_factor toan app
        let mut app = App {
            docs: Vec::new(),
            active: 0,
            next_id: 1,
            dark: dark_now,
            theme_mode: init_theme_mode,
            reading_font: if session.reading_font.is_empty() { default_reading_font() } else { session.reading_font.clone() },
            page_width: if session.page_width.is_empty() { default_page_width() } else { session.page_width.clone() },
            math_mode_latex: def_math_latex,
            default_math_latex: def_math_latex,
            per_file_state: session.per_file_state.clone(),
            view: ViewMode::Preview, // mac dinh: Xem truoc
            show_toc: session.show_toc,
            toc_collapsed: HashSet::new(),
            toc_all_collapsed: false,
            active_toc_off: None,
            find_open: false,
            find_text: String::new(),
            replace_text: String::new(),
            zoom: if session.zoom > 0.2 && session.zoom < 4.0 { session.zoom } else { 1.0 },
            prev_layout: (9, true, false, true, egui::Rect::NOTHING),
            img_cache: std::collections::HashMap::new(),
            find_goto: None,
            toc_goto: None,
            status: String::new(),
            ipc_rx: None,
            close_req: None,
            allow_exit: false,
            last_mtime_check: Instant::now(),
            untitled_no: 0,
            ribbon: features::RibbonTab::File,
            ribbon_open: session.ribbon_open,
            recent: session.recent.clone(),
            closed: closed_init,
            dialog: None,
            fx_opts: fixer::Opts::recommended(),
            fx_changes: Vec::new(),
            fx_dirty: true,
            fx_undo: None,
            fx_hint: String::new(),
            fm_result: None,
            autosave: session.autosave,
            last_autosave: Instant::now(),
            fullscreen: false,
            word_wrap: session.word_wrap,
            zen_mode: false,
            cmd_open: false,
            cmd_just_opened: false,
            cmd_query: String::new(),
            cmd_idx: 0,
            toc_filter: String::new(),
            sidebar_tab: session.sidebar_tab.min(1),
            sync_scroll: session.sync_scroll,
            ed_last_y: 0.0,
            pv_last_y: 0.0,
            ed_max_y: 1.0,
            pv_max_y: 1.0,
            ed_scrollable_y: 0.0,
            pv_scrollable_y: 0.0,
            start_last_y: 0.0,
            start_scrollable_y: 0.0,
            pending_ed_y: None,
            pending_ed_ratio: None,
            pending_pv_ratio: None,
            toc_width: session.toc_width,
            split_width: session.split_width,
            window_size: session.window_size,
            window_pos: session.window_pos,
            smart_edit: session.smart_edit,
            tree_expanded: HashSet::new(),
            folder_query: String::new(),
            lightbox: None,
            rename_req: None,
            sym_tab: 0,
            pinned_keys: session.pinned_files.iter().map(|s| norm_path_key(Path::new(s))).collect(),
            docx_opts: session.docx_opts.clone(),
            docx_dlg_open: false,
            batch_open: false,
            batch_cfg: export::BatchConfig::default(),
            batch_report: Vec::new(),
        };
        // Tat zoom mac dinh toan cua so cua egui de Ctrl++/Ctrl+-/Ctrl+Wheel chi zoom noi dung
        cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);
        set_accent_index(std::env::var("MDT_ACCENT").ok().and_then(|a| a.parse().ok()).unwrap_or(session.accent as usize));
        apply_theme(&cc.egui_ctx, dark_now);

        // v0.8.0: Luon khoi phuc cac tab cu dang mo do truoc, roi GHEP THEM file moi tu Explorer/CLI
        if session.restore {
            for s in &session.files {
                let p = PathBuf::from(s);
                if p.exists() {
                    app.open_path_no_persist(&p);
                }
            }
        }
        let had_cli_files = !initial_files.is_empty();
        for f in &initial_files {
            app.open_path_no_persist(f);
        }
        if !had_cli_files {
            if let Some(af) = &session.active_file {
                let target = PathBuf::from(af);
                if let Some(idx) = app.docs.iter().position(|d| d.path.as_deref().map(|p| same_path(p, &target)).unwrap_or(false)) {
                    app.switch_to_tab(idx);
                }
            }
        }
        if app.docs.is_empty() {
            app.new_doc();
        }
        // (che do kiem thu giao dien) MDT_TAB=0..6, MDT_DIALOG=fixer|formulas|stats|shortcuts|syntax|about, MDT_VIEW=edit|split
        if let Ok(t) = std::env::var("MDT_TAB") {
            if let Ok(n) = t.parse::<usize>() {
                if let Some((tab, _)) = features::RibbonTab::ALL.get(n) {
                    app.ribbon = *tab;
                }
            }
        }
        if let Ok(a) = std::env::var("MDT_ANCHOR") {
            app.goto_anchor(&cc.egui_ctx, &a);
        }
        match std::env::var("MDT_VIEW").as_deref() {
            Ok("edit") => app.view = ViewMode::Edit,
            Ok("split") => app.view = ViewMode::Split,
            _ => {}
        }
        match std::env::var("MDT_DIALOG").as_deref() {
            Ok("fixer") => app.open_fixer(),
            Ok("formulas") => app.run_formula_check(),
            Ok("stats") => app.dialog = Some(features::Dialog::Stats),
            Ok("shortcuts") => app.dialog = Some(features::Dialog::Shortcuts),
            Ok("syntax") => app.dialog = Some(features::Dialog::Syntax),
            Ok("about") => app.dialog = Some(features::Dialog::About),
            _ => {}
        }
        app
    }

    fn new_doc(&mut self) {
        self.untitled_no += 1;
        let id = self.next_id;
        self.next_id += 1;
        self.docs.push(Doc {
            id,
            path: None,
            text: String::new(),
            saved_text: String::new(),
            last_snap_text: String::new(),
            enc: Enc::Utf8,
            mtime: None,
            ast: Vec::new(),
            toc: Vec::new(),
            ast_hash: u64::MAX,
            cursor_char: 0,
            sel_start: 0,
            sel_end: 0,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_snap_time: Instant::now(),
            math_overrides: HashSet::new(),
            code_wrap_overrides: HashSet::new(),
            pinned: false,
        });
        self.active = self.docs.len() - 1;
        self.math_mode_latex = self.default_math_latex;
    }

    fn record_current_file_state(&mut self) {
        if let Some(path) = self.docs.get(self.active).and_then(|d| d.path.as_ref()) {
            let key = norm_path_key(path);
            self.per_file_state.insert(
                key,
                FileViewState {
                    view: self.view.as_str().to_string(),
                    math_mode: if self.math_mode_latex { "latex" } else { "mathtype" }.to_string(),
                },
            );
        }
    }

    fn apply_file_state_for(&mut self, path: &Path) {
        let key = norm_path_key(path);
        if let Some(st) = self.per_file_state.get(&key) {
            self.view = ViewMode::from_str(&st.view);
            self.math_mode_latex = st.math_mode == "latex";
        } else {
            self.math_mode_latex = self.default_math_latex;
        }
    }

    pub fn switch_to_tab(&mut self, idx: usize) {
        if idx >= self.docs.len() {
            return;
        }
        self.active = idx;
        let path_opt = self.docs.get(idx).and_then(|d| d.path.clone());
        if let Some(p) = path_opt {
            self.apply_file_state_for(&p);
        } else {
            self.math_mode_latex = self.default_math_latex;
        }
        self.toc_collapsed.clear();
        self.toc_all_collapsed = false;
        self.active_toc_off = None;
    }

    pub fn set_view_mode(&mut self, mode: ViewMode) {
        self.view = mode;
        self.record_current_file_state();
        self.persist_session();
    }

    pub fn set_math_mode_latex(&mut self, latex: bool) {
        self.math_mode_latex = latex;
        self.default_math_latex = latex;
        if let Some(doc) = self.docs.get_mut(self.active) {
            doc.math_overrides.clear();
        }
        self.record_current_file_state();
        self.status = if latex {
            "Chế độ công thức: LaTeX gốc".into()
        } else {
            "Chế độ công thức: Chuẩn MathType".into()
        };
        self.persist_session();
    }

    pub fn set_theme_mode_app(&mut self, ctx: &egui::Context, mode: u8) {
        self.theme_mode = mode.min(2);
        self.dark = self.theme_mode == 2;
        set_theme_mode(self.theme_mode);
        apply_theme(ctx, self.dark);
        self.persist_session();
    }

    fn open_path_no_persist(&mut self, path: &Path) {
        if path.is_dir() {
            let mut entries: Vec<PathBuf> = Vec::new();
            collect_md_files(path, &mut entries, 0);
            entries.sort();
            for e in entries {
                self.open_path_no_persist(&e);
            }
            return;
        }
        if !path.exists() {
            self.status = format!("Không tìm thấy file: {}", path.display());
            return;
        }
        if let Some(idx) = self.docs.iter().position(|d| {
            d.path.as_deref().map(|p| same_path(p, path)).unwrap_or(false)
        }) {
            self.switch_to_tab(idx);
            return;
        }
        match Doc::load_from(path) {
            Ok(mut doc) => {
                doc.id = self.next_id;
                self.next_id += 1;
                doc.pinned = self.pinned_keys.contains(&norm_path_key(path));
                doc.refresh_ast();
                self.status = format!("Đã mở: {}", path.display());
                self.docs.push(doc);
                self.active = self.docs.len() - 1;
                self.apply_file_state_for(path);
            }
            Err(e) => {
                self.status = format!("Không đọc được {}: {e}", path.display());
            }
        }
    }

    fn open_path(&mut self, path: &Path) {
        self.open_path_no_persist(path);
        if path.is_file() && path.exists() {
            self.push_recent(path);
        } else {
            self.persist_session();
        }
    }

    fn save_doc(&mut self, idx: usize, force_dialog: bool) -> bool {
        if idx >= self.docs.len() {
            return false;
        }
        if self.docs[idx].path.is_none() || force_dialog {
            let start = self.docs[idx]
                .path
                .clone()
                .unwrap_or_else(|| PathBuf::from("tai-lieu.md"));
            let picked = rfd::FileDialog::new()
                .set_title("Lưu thành…")
                .set_file_name(start.file_name().unwrap_or_default().to_string_lossy())
                .add_filter("Markdown", &["md", "markdown"])
                .save_file();
            match picked {
                Some(p) => self.docs[idx].path = Some(p),
                None => return false,
            }
        }
        let doc = &mut self.docs[idx];
        let path = doc.path.clone().unwrap();
        let bytes = encode_text(&doc.text, doc.enc);
        match std::fs::write(&path, bytes) {
            Ok(()) => {
                doc.saved_text = doc.text.clone();
                doc.mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
                self.status = format!("Đã lưu: {}", path.display());
                self.push_recent(&path);
                true
            }
            Err(e) => {
                self.status = format!("Lỗi khi lưu {}: {e}", path.display());
                false
            }
        }
    }

    fn fmt(&mut self, kind: FmtKind) {
        if self.view == ViewMode::Preview {
            self.set_view_mode(ViewMode::Split);
        }
        let Some(doc) = self.docs.get_mut(self.active) else { return };
        doc.push_undo();
        let id = doc.id;
        let (a, b) = fmt_apply_doc(doc, kind);
        if let Some(d) = self.docs.get_mut(self.active) {
            d.sel_start = a;
            d.sel_end = b;
            d.cursor_char = b;
            d.push_undo();
        }
        self.find_goto = Some((id, a, b));
    }

    pub fn undo_active(&mut self) {
        if let Some(doc) = self.docs.get_mut(self.active) {
            if doc.undo() {
                let id = doc.id;
                let pos = doc.cursor_char.min(doc.text.chars().count());
                self.find_goto = Some((id, pos, pos));
                self.status = "Đã hoàn tác.".into();
            } else {
                self.status = "Không còn bước nào để hoàn tác.".into();
            }
        }
    }

    pub fn redo_active(&mut self) {
        if let Some(doc) = self.docs.get_mut(self.active) {
            if doc.redo() {
                let id = doc.id;
                let pos = doc.cursor_char.min(doc.text.chars().count());
                self.find_goto = Some((id, pos, pos));
                self.status = "Đã làm lại.".into();
            } else {
                self.status = "Không còn bước nào để làm lại.".into();
            }
        }
    }

    fn set_zoom(&mut self, ctx: &egui::Context, z: f32) {
        let z = ((z * 10.0).round() / 10.0).clamp(0.6, 2.5);
        if (self.zoom - z).abs() > 0.001 {
            self.zoom = z;
            self.persist_session();
            ctx.request_repaint();
        }
    }

    fn replace_all(&mut self) {
        if self.find_text.is_empty() {
            return;
        }
        let needle = self.find_text.clone();
        let repl = self.replace_text.clone();
        let Some(doc) = self.docs.get_mut(self.active) else { return };
        doc.push_undo();
        let mut count = 0usize;
        let mut from = 0usize;
        while let Some(pos) = find_ci_from(&doc.text, &needle, from) {
            replace_char_range(&mut doc.text, pos, pos + needle.chars().count(), &repl);
            from = pos + repl.chars().count();
            count += 1;
            if count > 100_000 {
                break;
            }
        }
        doc.push_undo();
        self.status = format!("Đã thay thế {count} chỗ");
    }

    fn replace_next(&mut self, ctx: &egui::Context) {
        if self.find_text.is_empty() {
            return;
        }
        let needle = self.find_text.clone();
        let repl = self.replace_text.clone();
        let Some(doc) = self.docs.get_mut(self.active) else { return };
        doc.push_undo();
        let (sa, sb) = sel_text(doc);
        let cur_sel = slice_chars(&doc.text, sa, sb).to_lowercase();
        if sa < sb && cur_sel == needle.to_lowercase() {
            replace_char_range(&mut doc.text, sa, sb, &repl);
            doc.cursor_char = sa + repl.chars().count();
        } else if let Some(pos) = find_ci_from(&doc.text, &needle, doc.cursor_char) {
            replace_char_range(&mut doc.text, pos, pos + needle.chars().count(), &repl);
            doc.cursor_char = pos + repl.chars().count();
        } else {
            self.status = format!("Không tìm thấy: {}", self.find_text);
            return;
        }
        doc.push_undo();
        self.do_find_next(ctx);
    }

    fn persist_session(&self) {
        let files = self
            .docs
            .iter()
            .filter_map(|d| d.path.as_ref().map(|p| p.to_string_lossy().into_owned()))
            .collect();
        let active_file = self
            .docs
            .get(self.active)
            .and_then(|d| d.path.as_ref().map(|p| p.to_string_lossy().into_owned()));
        let closed = self
            .closed
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
        let theme_mode = match self.theme_mode {
            1 => "sepia",
            2 => "dark",
            _ => "light",
        }
        .to_string();
        let mut pfs = self.per_file_state.clone();
        if let Some(path) = self.docs.get(self.active).and_then(|d| d.path.as_ref()) {
            pfs.insert(
                norm_path_key(path),
                FileViewState {
                    view: self.view.as_str().to_string(),
                    math_mode: if self.math_mode_latex { "latex" } else { "mathtype" }.to_string(),
                },
            );
        }
        let pinned_files = self
            .docs
            .iter()
            .filter(|d| d.pinned)
            .filter_map(|d| d.path.as_ref().map(|p| p.to_string_lossy().into_owned()))
            .collect();
        save_session(&Session {
            files,
            active_file,
            closed,
            per_file_state: pfs,
            dark: self.dark,
            theme_mode,
            reading_font: self.reading_font.clone(),
            page_width: self.page_width.clone(),
            math_mode: if self.default_math_latex { "latex" } else { "mathtype" }.to_string(),
            restore: true,
            zoom: self.zoom,
            recent: self.recent.clone(),
            autosave: self.autosave,
            accent: accent_index() as u8,
            word_wrap: self.word_wrap,
            sync_scroll: self.sync_scroll,
            show_toc: self.show_toc,
            sidebar_tab: self.sidebar_tab,
            ribbon_open: self.ribbon_open,
            toc_width: self.toc_width,
            split_width: self.split_width,
            window_size: self.window_size,
            window_pos: self.window_pos,
            pinned_files,
            smart_edit: self.smart_edit,
            docx_opts: self.docx_opts.clone(),
        });
    }
}

// ------------------------------------------------------------------ theme
pub const AMBER: Color32 = Color32::from_rgb(217, 119, 6);

/// Bon mau chu dao (ten, sang, toi) — lay tu `ui_tokens::ACCENTS` (>= 4.5:1 voi chu tren nut).
pub const ACCENTS: [(&str, Color32, Color32); 4] = ui_tokens::ACCENTS;
static ACCENT_IDX: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
/// 0 = Light, 1 = Sepia (Giay am), 2 = Dark
static THEME_MODE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

pub fn is_sepia() -> bool {
    THEME_MODE.load(std::sync::atomic::Ordering::Relaxed) == 1
}

pub fn set_theme_mode(m: u8) {
    THEME_MODE.store(m.min(2), std::sync::atomic::Ordering::Relaxed);
}

pub fn accent_index() -> usize {
    (ACCENT_IDX.load(std::sync::atomic::Ordering::Relaxed) as usize).min(ACCENTS.len() - 1)
}

pub fn set_accent_index(i: usize) {
    ACCENT_IDX.store(i.min(ACCENTS.len() - 1) as u8, std::sync::atomic::Ordering::Relaxed);
}

/// Mau chu dao hien tai theo theme.
pub fn accent(dark: bool) -> Color32 {
    let (_, l, d) = ACCENTS[accent_index()];
    if dark { d } else { l }
}

pub fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    ui_tokens::rgb(r, g, b)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    ui_tokens::mix(a, b, t)
}

/// Nen nhat pha mau chu dao (nut dang chon, hang dang tro).
pub fn accent_soft(dark: bool) -> Color32 {
    let p = ui_tokens::palette(dark, is_sepia());
    if dark {
        mix(p.chrome, accent(true), 0.22)
    } else if is_sepia() {
        mix(p.paper, accent(false), 0.12)
    } else {
        mix(Color32::WHITE, accent(false), 0.11)
    }
}

/// Mau bieu tuong theo nhom lenh: sac do (0..360) -> mau doc duoc tren nen hien tai.
#[allow(dead_code)]
pub fn hue_color(hue: f32, dark: bool) -> Color32 {
    let (s, l) = if dark { (0.85, 0.70) } else { (0.78, 0.40) };
    let c = (1.0 - (2.0 * l - 1.0f32).abs()) * s;
    let h = (hue % 360.0) / 60.0;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    Color32::from_rgb(((r + m) * 255.0) as u8, ((g + m) * 255.0) as u8, ((b + m) * 255.0) as u8)
}

/// Mau nen "chrome" (toolbar / status / TOC) theo theme hien tai.
pub fn chrome_fill(dark: bool) -> Color32 {
    ui_tokens::palette(dark, is_sepia()).chrome
}

/// Mau nen dai phia sau cac tab (khac voi nen noi dung).
pub fn tabstrip_fill(dark: bool) -> Color32 {
    ui_tokens::palette(dark, is_sepia()).tabstrip
}

/// Mau nen vung noi dung (khop panel_fill cua theme) - dung de lap day panel
/// tranh vung "trong suot" lo nen den cua he dieu hanh.
pub fn canvas_fill(dark: bool) -> Color32 {
    ui_tokens::palette(dark, is_sepia()).canvas
}

pub fn content_fill(dark: bool) -> Color32 {
    ui_tokens::palette(dark, is_sepia()).paper
}

pub fn border_color(dark: bool) -> Color32 {
    ui_tokens::palette(dark, is_sepia()).hairline
}

fn apply_theme(ctx: &egui::Context, dark: bool) {
    use egui::{Stroke, Style, TextStyle};
    let mut style = Style::default();
    let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    let sepia = is_sepia();
    let pal = ui_tokens::palette(dark, sepia);
    let ac = accent(dark);
    let soft = accent_soft(dark);
    let on_ac = ui_tokens::on_accent(dark);

    v.window_fill = pal.elevated;
    v.panel_fill = pal.paper;
    v.faint_bg_color = pal.surface_muted;
    v.extreme_bg_color = if dark { pal.tabstrip } else { pal.paper };
    v.code_bg_color = pal.code_bg;
    v.selection.bg_fill = mix(pal.paper, ac, if dark { 0.38 } else { 0.22 });
    v.selection.stroke = Stroke::new(1.0_f32, if dark { Color32::WHITE } else { mix(pal.ink, ac, 0.55) });
    v.hyperlink_color = ac;
    v.window_shadow = ui_tokens::popover_shadow(dark, sepia);
    v.popup_shadow = ui_tokens::popover_shadow(dark, sepia);
    v.window_stroke = Stroke::new(1.0_f32, pal.hairline);

    v.widgets.noninteractive.bg_fill = pal.paper;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, pal.hairline);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, pal.ink);
    v.widgets.inactive.bg_fill = if dark { rgb(74, 86, 108) } else if sepia { rgb(192, 176, 148) } else { rgb(186, 197, 214) };
    v.widgets.inactive.weak_bg_fill = pal.surface_muted;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, pal.hairline);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, pal.ink);
    v.widgets.hovered.bg_fill = if dark { rgb(104, 118, 142) } else if sepia { rgb(168, 150, 120) } else { rgb(148, 163, 184) };
    v.widgets.hovered.weak_bg_fill = soft;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, mix(pal.hairline_strong, ac, 0.45));
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, if dark { Color32::WHITE } else { pal.ink });
    v.widgets.active.bg_fill = ac;
    v.widgets.active.weak_bg_fill = mix(soft, ac, 0.30);
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, ac);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, on_ac);
    v.widgets.open.bg_fill = pal.surface_muted;
    v.widgets.open.weak_bg_fill = soft;
    v.widgets.open.bg_stroke = Stroke::new(1.0_f32, pal.hairline_strong);

    let rounding8 = egui::Rounding::same(8.0);
    v.widgets.noninteractive.rounding = rounding8;
    v.widgets.inactive.rounding = rounding8;
    v.widgets.hovered.rounding = rounding8;
    v.widgets.active.rounding = rounding8;
    v.widgets.open.rounding = rounding8;
    v.window_rounding = egui::Rounding::same(14.0);
    v.menu_rounding = egui::Rounding::same(10.0);
    v.striped = false;
    v.slider_trailing_fill = true;
    style.visuals = v;
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.spacing.window_margin = egui::Margin::same(14.0);
    // Thanh cuon tinh gon, chiem cho rieng (khong de len noi dung)
    style.spacing.scroll = egui::style::ScrollStyle::solid();
    style.spacing.scroll.bar_width = 9.0;
    style.spacing.scroll.dormant_background_opacity = 0.16;
    style.spacing.scroll.dormant_handle_opacity = 0.45;
    style.spacing.scroll.active_background_opacity = 0.32;
    style.spacing.scroll.active_handle_opacity = 0.72;
    style.spacing.interact_size.y = 28.0;
    style.interaction.tooltip_delay = 0.22;
    style.text_styles.insert(TextStyle::Body, FontId::proportional(14.5));
    style.text_styles.insert(TextStyle::Button, FontId::proportional(13.5));
    style.text_styles.insert(TextStyle::Monospace, FontId::monospace(13.0));
    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(19.0, egui::FontFamily::Name("InterSemiBold".into())),
    );
    style.text_styles.insert(TextStyle::Small, FontId::proportional(11.5));
    // egui giu style rieng cho chu de sang va toi theo he thong; ep chu de truoc khi dat style
    // de che do toi/sang cua ung dung khong bi lech so voi he dieu hanh
    ctx.set_theme(if dark { egui::Theme::Dark } else { egui::Theme::Light });
    ctx.set_style(style);
}

fn same_path(a: &Path, b: &Path) -> bool {
    let ca = a.canonicalize().unwrap_or_else(|_| a.to_path_buf());
    let cb = b.canonicalize().unwrap_or_else(|_| b.to_path_buf());
    ca == cb
}

fn collect_md_files(dir: &Path, out: &mut Vec<PathBuf>, depth: usize) {
    if depth > 6 {
        return;
    }
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                collect_md_files(&p, out, depth + 1);
            } else if is_md_path(&p) {
                out.push(p);
            }
        }
    }
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "dejavu".to_owned(),
        FontData::from_static(include_bytes!("../assets/DejaVuSans.ttf")),
    );
    fonts.font_data.insert(
        "dejavu-bold".to_owned(),
        FontData::from_static(include_bytes!("../assets/DejaVuSans-Bold.ttf")),
    );
    fonts.font_data.insert(
        "inter".to_owned(),
        FontData::from_static(include_bytes!("../assets/Inter-Regular.ttf")),
    );
    fonts.font_data.insert(
        "inter-semibold".to_owned(),
        FontData::from_static(include_bytes!("../assets/Inter-SemiBold.ttf")),
    );
    fonts.font_data.insert(
        "inter-bold".to_owned(),
        FontData::from_static(include_bytes!("../assets/Inter-Bold.ttf")),
    );
    fonts.font_data.insert(
        "jetbrains-mono".to_owned(),
        FontData::from_static(include_bytes!("../assets/JetBrainsMono-Regular.ttf")),
    );
    fonts.font_data.insert(
        "dejavu-mono".to_owned(),
        FontData::from_static(include_bytes!("../assets/DejaVuSansMono.ttf")),
    );
    {
        let fam = fonts.families.entry(FontFamily::Proportional).or_default();
        fam.insert(0, "inter".to_owned());
        fam.insert(1, "dejavu".to_owned());
    }
    {
        let fam = fonts.families.entry(FontFamily::Monospace).or_default();
        fam.insert(0, "jetbrains-mono".to_owned());
        fam.insert(1, "dejavu-mono".to_owned());
    }
    fonts.families.insert(
        FontFamily::Name("InterSemiBold".into()),
        vec!["inter-semibold".to_owned(), "inter-bold".to_owned(), "dejavu-bold".to_owned()],
    );
    fonts.families.insert(
        FontFamily::Name("DejaVuBold".into()),
        vec!["inter-bold".to_owned(), "dejavu-bold".to_owned()],
    );
    // ---- v0.8.0: Nap dong font toan hoc serif (Cambria Math tren Windows) & font doc ----
    // Khong nhung font ban quyen vao repo; tu nap tu he dieu hanh, du phong DejaVuSans.
    let mut math_chain: Vec<String> = Vec::new();
    let mut math_bold_chain: Vec<String> = Vec::new();
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\cambria.ttc") {
        let mut fd = FontData::from_owned(bytes.clone());
        fd.index = 1; // index 1 = Cambria Math trong cambria.ttc
        fonts.font_data.insert("cambria-math".to_owned(), fd);
        math_chain.push("cambria-math".to_owned());
        math_bold_chain.push("cambria-math".to_owned());

        let mut fd0 = FontData::from_owned(bytes);
        fd0.index = 0; // index 0 = Cambria (serif doc)
        fonts.font_data.insert("cambria-serif".to_owned(), fd0);
    }
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\DejaVuMathTeXGyre.ttf") {
        fonts.font_data.insert("dejavu-math".to_owned(), FontData::from_owned(bytes));
        math_chain.push("dejavu-math".to_owned());
        math_bold_chain.push("dejavu-math".to_owned());
    }
    math_chain.push("dejavu".to_owned());
    math_bold_chain.push("dejavu-bold".to_owned());
    fonts.families.insert(FontFamily::Name("MathFont".into()), math_chain);
    fonts.families.insert(FontFamily::Name("MathFontBold".into()), math_bold_chain);

    let mut serif_chain: Vec<String> = Vec::new();
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\times.ttf") {
        fonts.font_data.insert("times-serif".to_owned(), FontData::from_owned(bytes));
        serif_chain.push("times-serif".to_owned());
    } else if fonts.font_data.contains_key("cambria-serif") {
        serif_chain.push("cambria-serif".to_owned());
    }
    serif_chain.push("dejavu".to_owned());
    fonts.families.insert(FontFamily::Name("ReadingSerif".into()), serif_chain);

    let mut segoe_chain: Vec<String> = Vec::new();
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
        fonts.font_data.insert("segoe-ui".to_owned(), FontData::from_owned(bytes));
        segoe_chain.push("segoe-ui".to_owned());
    }
    segoe_chain.push("inter".to_owned());
    segoe_chain.push("dejavu".to_owned());
    fonts.families.insert(FontFamily::Name("ReadingSegoe".into()), segoe_chain);
    ctx.set_fonts(fonts);
}

fn reading_font_family(reading_font: &str) -> FontFamily {
    match reading_font {
        "serif" => FontFamily::Name("ReadingSerif".into()),
        "segoe" => FontFamily::Name("ReadingSegoe".into()),
        _ => FontFamily::Proportional,
    }
}

// ------------------------------------------------------------------ dinh dang
fn byte_of_char(s: &str, char_idx: usize) -> usize {
    s.char_indices().nth(char_idx).map(|(b, _)| b).unwrap_or(s.len())
}

fn replace_char_range(text: &mut String, a: usize, b: usize, with: &str) {
    let ba = byte_of_char(text, a);
    let bb = byte_of_char(text, b);
    text.replace_range(ba..bb, with);
}

fn sel_text(doc: &Doc) -> (usize, usize) {
    let n = doc.text.chars().count();
    let a = doc.sel_start.min(n);
    let b = doc.sel_end.min(n);
    if a <= b { (a, b) } else { (b, a) }
}

fn slice_chars(text: &str, a: usize, b: usize) -> String {
    text.chars().skip(a).take(b.saturating_sub(a)).collect()
}

/// Boc (hoac go boc neu da boc) vung chon bang cap dau before/after.
fn fmt_wrap(doc: &mut Doc, before: &str, after: &str) -> (usize, usize) {
    let (a, b) = sel_text(doc);
    let bl = before.chars().count();
    let al = after.chars().count();
    if b > a {
        if a >= bl
            && slice_chars(&doc.text, a - bl, a) == before
            && slice_chars(&doc.text, b, b + al) == after
        {
            replace_char_range(&mut doc.text, b, b + al, "");
            replace_char_range(&mut doc.text, a - bl, a, "");
            return (a - bl, b - bl);
        }
        let inner = slice_chars(&doc.text, a, b);
        if inner.starts_with(before) && inner.ends_with(after) && inner.chars().count() >= bl + al {
            replace_char_range(&mut doc.text, b - al, b, "");
            replace_char_range(&mut doc.text, a, a + bl, "");
            return (a, b - bl - al);
        }
        replace_char_range(&mut doc.text, b, b, after);
        replace_char_range(&mut doc.text, a, a, before);
        (a + bl, b + bl)
    } else {
        replace_char_range(&mut doc.text, a, a, &format!("{before}{after}"));
        (a + bl, a + bl)
    }
}

#[derive(Clone, Copy)]
enum LineMode {
    Heading(u8),
    Quote,
    Bullet,
    Numbered,
    Task,
}

fn strip_heading_prefix(line: &str) -> String {
    let s = line.trim_start_matches('#');
    let s = s.strip_prefix(' ').unwrap_or(s);
    s.to_string()
}

/// Ap dung kieu dong (tieu de / trich dan / danh sach) cho cac dong trong vung chon.
fn fmt_lines(doc: &mut Doc, mode: LineMode) -> (usize, usize) {
    let (a, b) = sel_text(doc);
    let mut lines: Vec<String> = doc.text.split('\n').map(|s| s.to_string()).collect();
    // vi tri bat dau (char) cua tung dong
    let mut starts: Vec<usize> = Vec::with_capacity(lines.len());
    let mut off = 0usize;
    for ln in &lines {
        starts.push(off);
        off += ln.chars().count() + 1;
    }
    let mut li_a = 0usize;
    for (i, &st) in starts.iter().enumerate() {
        if st <= a {
            li_a = i;
        }
    }
    let mut li_b = li_a;
    for (i, &st) in starts.iter().enumerate() {
        if st < b || (b == a && st <= b) {
            li_b = i.max(li_a);
        }
    }
    if b > a {
        // neu vung chon ket thuc dung dau dong thi khong tinh dong do
        if let Some(&st) = starts.get(li_b) {
            if st == b && li_b > li_a {
                li_b -= 1;
            }
        }
    }
    let all_have = |pred: &dyn Fn(&str) -> bool| -> bool {
        lines[li_a..=li_b].iter().filter(|l| !l.trim().is_empty()).all(|l| pred(l))
    };
    match mode {
        LineMode::Heading(n) => {
            let hashes = "#".repeat(n as usize);
            for ln in &mut lines[li_a..=li_b] {
                let body = strip_heading_prefix(ln);
                *ln = format!("{hashes} {body}");
            }
        }
        LineMode::Quote => {
            if all_have(&|l: &str| l.starts_with("> ")) {
                for ln in &mut lines[li_a..=li_b] {
                    if let Some(s) = ln.strip_prefix("> ") {
                        *ln = s.to_string();
                    }
                }
            } else {
                for ln in &mut lines[li_a..=li_b] {
                    if !ln.trim().is_empty() {
                        *ln = format!("> {ln}");
                    }
                }
            }
        }
        LineMode::Bullet => {
            if all_have(&|l: &str| l.starts_with("- ")) {
                for ln in &mut lines[li_a..=li_b] {
                    if let Some(s) = ln.strip_prefix("- ") {
                        *ln = s.to_string();
                    }
                }
            } else {
                for ln in &mut lines[li_a..=li_b] {
                    if !ln.trim().is_empty() && !ln.starts_with("- ") {
                        *ln = format!("- {ln}");
                    }
                }
            }
        }
        LineMode::Task => {
            let is_task = |l: &str| l.starts_with("- [ ] ") || l.starts_with("- [x] ");
            if all_have(&is_task) {
                for ln in &mut lines[li_a..=li_b] {
                    if let Some(s) = ln.strip_prefix("- [ ] ").or_else(|| ln.strip_prefix("- [x] ")) {
                        *ln = s.to_string();
                    }
                }
            } else {
                for ln in &mut lines[li_a..=li_b] {
                    if !ln.trim().is_empty() && !is_task(ln) {
                        *ln = format!("- [ ] {ln}");
                    }
                }
            }
        }
        LineMode::Numbered => {
            let num_prefix = |l: &str| -> Option<usize> {
                let digits: usize = l.chars().take_while(|c| c.is_ascii_digit()).count();
                if digits > 0 && l.chars().nth(digits) == Some('.') && l.chars().nth(digits + 1) == Some(' ') {
                    Some(digits + 2)
                } else {
                    None
                }
            };
            if all_have(&|l: &str| num_prefix(l).is_some()) {
                for ln in &mut lines[li_a..=li_b] {
                    if let Some(k) = num_prefix(ln) {
                        *ln = ln.chars().skip(k).collect();
                    }
                }
            } else {
                let mut k = 0usize;
                for ln in &mut lines[li_a..=li_b] {
                    if !ln.trim().is_empty() {
                        k += 1;
                        if num_prefix(ln).is_none() {
                            *ln = format!("{k}. {ln}");
                        }
                    }
                }
            }
        }
    }
    doc.text = lines.join("\n");
    // vung chon moi: tu dau dong dau toi cuoi dong cuoi
    let mut starts2: Vec<usize> = Vec::with_capacity(lines.len());
    let mut off2 = 0usize;
    for ln in &lines {
        starts2.push(off2);
        off2 += ln.chars().count() + 1;
    }
    let na = starts2[li_a];
    let nb = starts2[li_b] + lines[li_b].chars().count();
    (na, nb)
}

#[derive(Clone, Copy, PartialEq)]
enum FmtKind {
    Bold,
    Italic,
    Strike,
    Code,
    H1,
    H2,
    H3,
    Quote,
    Bullet,
    Numbered,
    Task,
    Link,
    Image,
    Table,
    Fence,
    Hr,
}

/// Ap dung mot thao tac dinh dang len tai lieu; tra ve vung chon moi.
fn fmt_apply_doc(doc: &mut Doc, kind: FmtKind) -> (usize, usize) {
    match kind {
        FmtKind::Bold => fmt_wrap(doc, "**", "**"),
        FmtKind::Italic => fmt_wrap(doc, "*", "*"),
        FmtKind::Strike => fmt_wrap(doc, "~~", "~~"),
        FmtKind::Code => fmt_wrap(doc, "`", "`"),
        FmtKind::H1 => fmt_lines(doc, LineMode::Heading(1)),
        FmtKind::H2 => fmt_lines(doc, LineMode::Heading(2)),
        FmtKind::H3 => fmt_lines(doc, LineMode::Heading(3)),
        FmtKind::Quote => fmt_lines(doc, LineMode::Quote),
        FmtKind::Bullet => fmt_lines(doc, LineMode::Bullet),
        FmtKind::Numbered => fmt_lines(doc, LineMode::Numbered),
        FmtKind::Task => fmt_lines(doc, LineMode::Task),
        FmtKind::Link => {
            let (a, b) = sel_text(doc);
            if a == b {
                replace_char_range(&mut doc.text, a, a, "[](https://)");
                (a + 1, a + 1)
            } else {
                let sel = slice_chars(&doc.text, a, b);
                replace_char_range(&mut doc.text, a, b, &format!("[{sel}](https://)"));
                (b + 3, b + 11)
            }
        }
        FmtKind::Image => {
            let (a, b) = sel_text(doc);
            if a == b {
                replace_char_range(&mut doc.text, a, a, "![](duong-dan)");
                (a + 4, a + 13)
            } else {
                let sel = slice_chars(&doc.text, a, b);
                replace_char_range(&mut doc.text, a, b, &format!("![{sel}](duong-dan)"));
                (b + 3, b + 12)
            }
        }
        FmtKind::Table => {
            let (a, b) = sel_text(doc);
            let tpl = "\n| Cột 1 | Cột 2 | Cột 3 |\n| --- | --- | --- |\n|  |  |  |\n";
            replace_char_range(&mut doc.text, a, b, tpl);
            (a + 3, a + 8)
        }
        FmtKind::Fence => {
            let (a, b) = sel_text(doc);
            if a == b {
                replace_char_range(&mut doc.text, a, a, "```\n\n```");
                (a + 4, a + 4)
            } else {
                let sel = slice_chars(&doc.text, a, b);
                replace_char_range(&mut doc.text, a, b, &format!("```\n{sel}\n```"));
                (a + 4, b + 4)
            }
        }
        FmtKind::Hr => {
            let (a, b) = sel_text(doc);
            replace_char_range(&mut doc.text, a, b, "\n\n---\n\n");
            let na = a + 5;
            (na, na)
        }
    }
}

#[derive(Clone, Copy)]
enum MenuAct {
    Cut,
    Copy,
    Paste,
    SelectAll,
    Fmt(FmtKind),
}

/// Tim kiem khong phan biet hoa thuong (theo ky tu), tra ve vi tri char bat dau.
fn find_ci_from(text: &str, needle: &str, from_char: usize) -> Option<usize> {
    let hay: Vec<char> = text.chars().map(|c| c.to_lowercase().next().unwrap_or(c)).collect();
    let nee: Vec<char> = needle.chars().map(|c| c.to_lowercase().next().unwrap_or(c)).collect();
    if nee.is_empty() || hay.len() < nee.len() || from_char > hay.len() - nee.len() {
        return None;
    }
    (from_char..=hay.len() - nee.len()).find(|&i| hay[i..i + nee.len()] == nee[..])
}

// ------------------------------------------------------------------ UI impl
impl App {
    fn active_doc(&mut self) -> Option<&mut Doc> {
        self.docs.get_mut(self.active)
    }

    fn goto_char(&mut self, ctx: &egui::Context, doc_id: u64, from: usize, to: usize, text: &str) {
        let id = egui::Id::new(("md-editor", doc_id));
        let mut state = egui::TextEdit::load_state(ctx, id).unwrap_or_default();
        state
            .cursor
            .set_char_range(Some(CCursorRange::two(CCursor::new(from), CCursor::new(to))));
        state.store(ctx, id);
        let _ = text;
    }

    fn do_find_next(&mut self, ctx: &egui::Context) {
        if self.find_text.is_empty() {
            return;
        }
        let Some(doc) = self.docs.get(self.active) else { return };
        let doc_id = doc.id;
        let chars: Vec<char> = doc.text.chars().collect();
        let needle: Vec<char> = self.find_text.chars().collect();
        if needle.is_empty() || chars.len() < needle.len() {
            return;
        }
        let lower = |c: &char| c.to_lowercase().next().unwrap_or(*c);
        let hay: Vec<char> = chars.iter().map(|c| lower(c)).collect();
        let nee: Vec<char> = needle.iter().map(|c| lower(c)).collect();
        let start = (doc.cursor_char + 1).min(hay.len());
        let find_from = |from: usize| -> Option<usize> {
            if hay.len() < nee.len() || from > hay.len() - nee.len() {
                return None;
            }
            (from..=hay.len() - nee.len()).find(|&i| hay[i..i + nee.len()] == nee[..])
        };
        let found = find_from(start).or_else(|| find_from(0));
        match found {
            Some(pos) => {
                if matches!(self.view, ViewMode::Preview) {
                    self.view = ViewMode::Split;
                }
                let text = doc.text.clone();
                self.goto_char(ctx, doc_id, pos, pos + nee.len(), &text);
                if let Some(d) = self.docs.get_mut(self.active) {
                    d.cursor_char = pos;
                }
            }
            None => {
                self.status = format!("Không tìm thấy: {}", self.find_text);
            }
        }
    }

    fn do_find_prev(&mut self, ctx: &egui::Context) {
        if self.find_text.is_empty() {
            return;
        }
        let Some(doc) = self.docs.get(self.active) else { return };
        let doc_id = doc.id;
        let chars: Vec<char> = doc.text.chars().collect();
        let needle: Vec<char> = self.find_text.chars().collect();
        if needle.is_empty() || chars.len() < needle.len() {
            return;
        }
        let lower = |c: &char| c.to_lowercase().next().unwrap_or(*c);
        let hay: Vec<char> = chars.iter().map(|c| lower(c)).collect();
        let nee: Vec<char> = needle.iter().map(|c| lower(c)).collect();
        let max_start = hay.len() - nee.len();
        let cur = doc.cursor_char.min(max_start);
        let found = (0..cur)
            .rev()
            .find(|&i| hay[i..i + nee.len()] == nee[..])
            .or_else(|| (0..=max_start).rev().find(|&i| hay[i..i + nee.len()] == nee[..]));
        if let Some(pos) = found {
            if matches!(self.view, ViewMode::Preview) {
                self.view = ViewMode::Split;
            }
            let text = doc.text.clone();
            self.goto_char(ctx, doc_id, pos, pos + nee.len(), &text);
            if let Some(d) = self.docs.get_mut(self.active) {
                d.cursor_char = pos;
            }
        } else {
            self.status = format!("Không tìm thấy: {}", self.find_text);
        }
    }

    fn find_match_count(&self) -> (usize, usize) {
        if self.find_text.is_empty() {
            return (0, 0);
        }
        let Some(doc) = self.docs.get(self.active) else { return (0, 0) };
        let hay: Vec<char> = doc.text.chars().map(|c| c.to_lowercase().next().unwrap_or(c)).collect();
        let nee: Vec<char> = self.find_text.chars().map(|c| c.to_lowercase().next().unwrap_or(c)).collect();
        if nee.is_empty() || hay.len() < nee.len() {
            return (0, 0);
        }
        let mut total = 0usize;
        let mut cur_idx = 0usize;
        let mut i = 0usize;
        while i + nee.len() <= hay.len() {
            if hay[i..i + nee.len()] == nee[..] {
                total += 1;
                if i <= doc.cursor_char {
                    cur_idx = total;
                }
                i += nee.len();
            } else {
                i += 1;
            }
        }
        (cur_idx, total)
    }

    fn check_external_changes(&mut self) {
        if self.last_mtime_check.elapsed() < Duration::from_millis(1200) {
            return;
        }
        self.last_mtime_check = Instant::now();
        for i in 0..self.docs.len() {
            let (path, old_mtime) = match &self.docs[i].path {
                Some(p) => (p.clone(), self.docs[i].mtime),
                None => continue,
            };
            let new_mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
            if new_mtime != old_mtime && new_mtime.is_some() {
                if self.docs[i].dirty() {
                    self.status = format!(
                        "Cảnh báo: {} vừa thay đổi trên đĩa (bản trong app chưa lưu)",
                        path.display()
                    );
                    self.docs[i].mtime = new_mtime;
                } else if let Ok(mut fresh) = Doc::load_from(&path) {
                    fresh.id = self.docs[i].id;
                    fresh.refresh_ast();
                    self.docs[i] = fresh;
                    self.status = format!("Đã tải lại từ đĩa: {}", path.display());
                }
            }
        }
    }

    fn close_tab_now(&mut self, idx: usize) {
        if idx < self.docs.len() {
            if let Some(p) = self.docs[idx].path.clone() {
                self.closed.retain(|x| x != &p);
                self.closed.push(p);
                if self.closed.len() > MAX_CLOSED {
                    self.closed.remove(0);
                }
            }
            self.docs.remove(idx);
            if self.docs.is_empty() {
                self.new_doc();
            } else if self.active >= self.docs.len() {
                self.switch_to_tab(self.docs.len() - 1);
            } else if idx < self.active {
                self.active -= 1;
            } else {
                self.switch_to_tab(self.active);
            }
            self.persist_session();
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // ---- IPC: file mo tu instance khac / Explorer ----
        let mut ipc_paths: Vec<PathBuf> = Vec::new();
        if let Some(rx) = &self.ipc_rx {
            while let Ok(msg) = rx.try_recv() {
                match msg {
                    IpcMsg::Open(paths) => ipc_paths.extend(paths),
                }
            }
        }
        if !ipc_paths.is_empty() || EGCTX.get().is_some() && false {
            // (focus da duoc gui kem repaint tu thread IPC)
        }
        if !ipc_paths.is_empty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            for p in &ipc_paths {
                let p = p.clone();
                self.open_path(&p);
            }
        }

        // Luu vi tri & kich thuoc cua so hien tai de khoi phuc lan sau
        ctx.input(|i| {
            let vp = i.viewport();
            if vp.maximized != Some(true) && vp.minimized != Some(true) {
                if let Some(r) = vp.outer_rect {
                    if r.width() >= 640.0 && r.height() >= 400.0 {
                        self.window_pos = Some([r.min.x, r.min.y]);
                    }
                }
                if let Some(r) = vp.inner_rect {
                    if r.width() >= 640.0 && r.height() >= 400.0 {
                        self.window_size = Some([r.width(), r.height()]);
                    }
                }
            }
        });

        // ---- dong cua so ----
        let close_requested = ctx.input(|i| i.viewport().close_requested());
        if close_requested && !self.allow_exit {
            if self.docs.iter().any(|d| d.dirty()) {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.close_req = Some(CloseReq::Exit);
            } else {
                self.persist_session();
            }
        }

        // ---- keo tha file vao ----
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        for p in dropped {
            self.open_path(&p);
        }

        // Khi bo cuc thay doi (doi che do xem, an/hien muc luc, doi kich thuoc
        // cua so) -> ep ve lai ngay vai khung hinh, tranh vung den con sot lai
        // tren Windows (khu vuc panel cu khong con duoc to nen nua).
        {
            let vc: u8 = match self.view { ViewMode::Edit => 0, ViewMode::Preview => 1, ViewMode::Split => 2 };
            let cur = (vc, self.show_toc, self.zen_mode, self.ribbon_open, ctx.input(|i| i.screen_rect()));
            let changed = cur != self.prev_layout;
            if changed {
                self.prev_layout = cur;
                ctx.request_repaint();
                ctx.request_repaint_after(std::time::Duration::from_millis(60));
            }
        }

        self.check_external_changes();
        self.tick_autosave();
        self.handle_extra_keys(ctx);
        if let Some(doc) = self.active_doc() {
            doc.refresh_ast();
        }

        // ---- v0.9.0: Dan anh tu clipboard / dan bang Excel (TSV) khi Ctrl+V ----
        let paste_img_or_tbl = ctx.input(|i| i.key_pressed(egui::Key::V) && i.modifiers.ctrl && !i.modifiers.shift)
            && !self.cmd_open
            && self.dialog.is_none();
        if paste_img_or_tbl && matches!(self.view, ViewMode::Edit | ViewMode::Split) {
            if let Ok(mut cb) = arboard::Clipboard::new() {
                if let Ok(img) = cb.get_image() {
                    let doc_dir = self.docs.get(self.active)
                        .and_then(|d| d.path.as_ref())
                        .and_then(|p| p.parent().map(|x| x.to_path_buf()));
                    let stem = self.docs.get(self.active)
                        .and_then(|d| d.path.as_ref())
                        .and_then(|p| p.file_stem())
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "anh".into());
                    match workspace::save_clipboard_png(doc_dir.as_deref(), &stem, img.width, img.height, &img.bytes) {
                        Ok((_full, md_path)) => {
                            self.insert_snippet(&format!("\n![ảnh dán]({md_path})\n"));
                            self.status = format!("Đã dán & lưu ảnh: {md_path}");
                        }
                        Err(e) => self.status = e,
                    }
                } else if let Ok(txt) = cb.get_text() {
                    if let Some(md_tbl) = workspace::tsv_to_markdown_table(&txt) {
                        self.insert_snippet(&format!("\n{md_tbl}\n"));
                        self.status = "Đã chuyển bảng Excel/Word thành bảng Markdown.".into();
                    }
                }
            }
        }

        // ---- v0.9.0: Smart Enter (tiep noi danh sach) & Tab / Shift+Tab (thut le) ----
        let focused_ed_pre = self.docs.get(self.active).map(|d| egui::Id::new(("md-editor", d.id)));
        let ed_is_focused = focused_ed_pre.is_some() && ctx.memory(|m| m.focused()) == focused_ed_pre;
        if self.smart_edit && ed_is_focused && !self.cmd_open && self.dialog.is_none() {
            let (k_tab, k_shift, k_enter_plain) = ctx.input(|i| {
                (
                    i.key_pressed(egui::Key::Tab) && !i.modifiers.ctrl && !i.modifiers.alt,
                    i.modifiers.shift,
                    i.key_pressed(egui::Key::Enter) && !i.modifiers.ctrl && !i.modifiers.alt && !i.modifiers.shift,
                )
            });
            if k_tab {
                if let Some(doc) = self.docs.get_mut(self.active) {
                    doc.push_undo();
                    let (a, b) = sel_text(doc);
                    let (new_t, na, nb) = workspace::indent_char_range(&doc.text, a, b, k_shift);
                    doc.text = new_t;
                    doc.sel_start = na;
                    doc.sel_end = nb;
                    doc.cursor_char = nb;
                    doc.push_undo();
                    let id = doc.id;
                    self.find_goto = Some((id, na, nb));
                }
                ctx.input_mut(|i| i.consume_key(if k_shift { egui::Modifiers::SHIFT } else { egui::Modifiers::NONE }, egui::Key::Tab));
            } else if k_enter_plain {
                if let Some(doc) = self.docs.get_mut(self.active) {
                    let cur = doc.cursor_char.min(doc.text.chars().count());
                    let before: String = doc.text.chars().take(cur).collect();
                    let line_start_char = before.rfind('\n').map(|b| before[..b].chars().count() + 1).unwrap_or(0);
                    let line_before = before.rsplit('\n').next().unwrap_or("");
                    if let Some((exit_list, prefix)) = workspace::smart_enter_continuation(line_before) {
                        doc.push_undo();
                        let id = doc.id;
                        if exit_list {
                            replace_char_range(&mut doc.text, line_start_char, cur, "");
                            doc.cursor_char = line_start_char;
                            doc.sel_start = line_start_char;
                            doc.sel_end = line_start_char;
                            self.find_goto = Some((id, line_start_char, line_start_char));
                        } else {
                            let n = prefix.chars().count();
                            replace_char_range(&mut doc.text, cur, cur, &prefix);
                            doc.cursor_char = cur + n;
                            doc.sel_start = cur + n;
                            doc.sel_end = cur + n;
                            self.find_goto = Some((id, cur + n, cur + n));
                        }
                        doc.push_undo();
                        ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
                    }
                }
            }
        }

        // ---- phim tat ----
        let input = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::N) && i.modifiers.ctrl,
                i.key_pressed(egui::Key::O) && i.modifiers.ctrl,
                i.key_pressed(egui::Key::S) && i.modifiers.ctrl && !i.modifiers.shift,
                i.key_pressed(egui::Key::S) && i.modifiers.ctrl && i.modifiers.shift,
                i.key_pressed(egui::Key::W) && i.modifiers.ctrl,
                i.key_pressed(egui::Key::F) && i.modifiers.ctrl,
                i.key_pressed(egui::Key::Num1) && i.modifiers.ctrl,
                i.key_pressed(egui::Key::Num2) && i.modifiers.ctrl,
                i.key_pressed(egui::Key::Num3) && i.modifiers.ctrl,
                i.key_pressed(egui::Key::Enter) && self.find_open,
                i.key_pressed(egui::Key::B) && i.modifiers.ctrl,
                i.key_pressed(egui::Key::I) && i.modifiers.ctrl,
                i.key_pressed(egui::Key::K) && i.modifiers.ctrl,
                i.key_pressed(egui::Key::H) && i.modifiers.ctrl,
                (i.key_pressed(egui::Key::Equals) || i.key_pressed(egui::Key::Plus)) && i.modifiers.ctrl,
                i.key_pressed(egui::Key::Minus) && i.modifiers.ctrl,
                i.key_pressed(egui::Key::Num0) && i.modifiers.ctrl,
            )
        });
        let (k_new, k_open, k_save, k_saveas, k_close, k_find, k_v1, k_v2, k_v3, k_enter,
             k_bold, k_italic, k_link, k_replace, k_zin, k_zout, k_z100) = input;
        if k_new {
            self.new_doc();
        }
        if k_open {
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
        if k_save {
            self.save_doc(self.active, false);
        }
        if k_saveas {
            self.save_doc(self.active, true);
        }
        if k_close {
            let idx = self.active;
            if self.docs.get(idx).map(|d| d.dirty()).unwrap_or(false) {
                self.close_req = Some(CloseReq::Tab(idx));
            } else {
                self.close_tab_now(idx);
            }
        }
        if k_find {
            self.find_open = true;
        }
        if k_v1 {
            self.set_view_mode(ViewMode::Edit);
        }
        if k_v2 {
            self.set_view_mode(ViewMode::Preview);
        }
        if k_v3 {
            self.set_view_mode(ViewMode::Split);
        }
        if k_enter && self.find_open && !self.find_text.is_empty() {
            self.do_find_next(ctx);
        }
        if k_bold {
            self.fmt(FmtKind::Bold);
        }
        if k_italic {
            self.fmt(FmtKind::Italic);
        }
        if k_link {
            self.fmt(FmtKind::Link);
        }
        if k_replace {
            self.find_open = true;
        }
        if k_zin {
            let z = self.zoom + 0.1;
            self.set_zoom(ctx, z);
        }
        if k_zout {
            let z = self.zoom - 0.1;
            self.set_zoom(ctx, z);
        }
        if k_z100 {
            self.set_zoom(ctx, 1.0);
        }
        // Ctrl + con lan chuot de phong to / thu nho noi dung
        let wheel_zoom = ctx.input(|i| {
            if i.modifiers.ctrl {
                let dy = i.raw_scroll_delta.y;
                if dy > 1.0 { 0.1 } else if dy < -1.0 { -0.1 } else { 0.0 }
            } else {
                0.0
            }
        });
        if wheel_zoom != 0.0 {
            let z = self.zoom + wheel_zoom;
            self.set_zoom(ctx, z);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::P) && i.modifiers.ctrl && i.modifiers.shift) {
            self.cmd_open = !self.cmd_open;
            self.cmd_query.clear();
            self.cmd_idx = 0;
            self.cmd_just_opened = self.cmd_open;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::M) && i.modifiers.alt) {
            self.set_math_mode_latex(!self.math_mode_latex);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.cmd_open {
                self.cmd_open = false;
            } else if self.find_open {
                self.find_open = false;
            }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::P) && i.modifiers.ctrl && !i.modifiers.shift) {
            self.export_pdf(ctx);
        }

        // ---- ribbon (File / Dinh dang / Chen / Xem / Xuat / Cong cu / Tro giup) + thanh tab ----
        self.ui_ribbon(ctx);

        // ---- thanh trang thai 3 vung (v0.7: luon hien Da luu / Chua luu, khong lap duong dan) ----
        if !self.zen_mode {
            let mut toggle_wrap = false;
            let mut toggle_sync = false;
            let mut toggle_math = false;
            let mut zoom_delta: i8 = 0;
            let sp_pal = ui_tokens::palette(self.dark, is_sepia());
            egui::TopBottomPanel::bottom("statusbar")
                .frame(
                    egui::Frame::default()
                        .fill(sp_pal.chrome)
                        .stroke(egui::Stroke::new(1.0_f32, sp_pal.hairline))
                        .inner_margin(egui::Margin::symmetric(12.0, 4.0)),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 7.0;
                        if let Some(doc) = self.docs.get(self.active) {
                            let (txt, fg) = if doc.dirty() {
                                ("● Chưa lưu", if self.dark { ui_tokens::STATUS_DIRTY_DARK } else { ui_tokens::STATUS_DIRTY_LIGHT })
                            } else {
                                ("● Đã lưu", if self.dark { ui_tokens::STATUS_SAVED_DARK } else { ui_tokens::STATUS_SAVED_LIGHT })
                            };
                            ui_tokens::badge_pill(
                                ui,
                                txt,
                                fg,
                                fg.gamma_multiply(if self.dark { 0.18 } else { 0.11 }),
                                Some(fg.gamma_multiply(0.32)),
                            );
                            let short_name = doc
                                .path
                                .as_ref()
                                .and_then(|p| p.file_name().map(|f| f.to_string_lossy().into_owned()))
                                .unwrap_or_else(|| "(tài liệu mới)".into());
                            let full_path = doc
                                .path
                                .as_ref()
                                .map(|p| p.display().to_string())
                                .unwrap_or_else(|| "Chưa lưu vào đĩa".into());
                            ui.add(egui::Label::new(RichText::new(short_name).size(12.0).color(sp_pal.ink_muted)).truncate())
                                .on_hover_text(full_path);
                            if !self.status.is_empty() && !self.status.starts_with("Đã mở:") {
                                ui.label(RichText::new("·").size(12.0).color(sp_pal.ink_subtle));
                                ui.add(egui::Label::new(RichText::new(&self.status).size(12.0).color(accent(self.dark))).truncate());
                            }
                            let words = doc.text.split_whitespace().count();
                            let chars = doc.text.chars().count();
                            let before: String = doc.text.chars().take(doc.cursor_char).collect();
                            let line = before.matches('\n').count() + 1;
                            let col_n = before.rsplit('\n').next().map(|s| s.chars().count()).unwrap_or(0) + 1;
                            let enc = doc.enc.label();
                            let ac = accent(self.dark);
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                ui.label(
                                    RichText::new(format!("{enc} · Dòng {line}, Cột {col_n} · {words} từ · {chars} ký tự"))
                                        .font(FontId::monospace(11.2))
                                        .color(sp_pal.ink_subtle),
                                );
                                // Cum Zoom dang pill gon
                                egui::Frame::default()
                                    .fill(sp_pal.surface_muted)
                                    .stroke(egui::Stroke::new(1.0_f32, sp_pal.hairline))
                                    .rounding(egui::Rounding::same(7.0))
                                    .inner_margin(egui::Margin::symmetric(3.0, 1.0))
                                    .show(ui, |ui| {
                                        ui.spacing_mut().item_spacing.x = 2.0;
                                        if ui
                                            .add(egui::Button::new(RichText::new("+").size(12.5).color(sp_pal.ink_muted)).frame(false).min_size(egui::vec2(18.0, 18.0)))
                                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                                            .on_hover_text("Phóng to (Ctrl++ hoặc Ctrl+Cuộn)")
                                            .clicked()
                                        {
                                            zoom_delta = 1;
                                        }
                                        if ui
                                            .add(egui::Button::new(RichText::new(format!("{:.0}%", self.zoom * 100.0)).font(FontId::monospace(11.0)).color(sp_pal.ink)).frame(false).min_size(egui::vec2(38.0, 18.0)))
                                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                                            .on_hover_text("Đặt lại thu phóng 100% (Ctrl+0)")
                                            .clicked()
                                        {
                                            zoom_delta = 2;
                                        }
                                        if ui
                                            .add(egui::Button::new(RichText::new("−").size(12.5).color(sp_pal.ink_muted)).frame(false).min_size(egui::vec2(18.0, 18.0)))
                                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                                            .on_hover_text("Thu nhỏ (Ctrl+- hoặc Ctrl+Cuộn)")
                                            .clicked()
                                        {
                                            zoom_delta = -1;
                                        }
                                    });
                                let s_lbl = if self.sync_scroll { "Đồng bộ" } else { "Độc lập" };
                                if ui_tokens::ghost_pill_btn(
                                    ui,
                                    s_lbl,
                                    "Bật / tắt cuộn đồng bộ 2 chiều giữa Soạn thảo và Xem trước",
                                    self.sync_scroll,
                                    ac,
                                    self.dark,
                                    is_sepia(),
                                )
                                .clicked()
                                {
                                    toggle_sync = true;
                                }
                                let w_lbl = if self.word_wrap { "Wrap" } else { "No Wrap" };
                                if ui_tokens::ghost_pill_btn(
                                    ui,
                                    w_lbl,
                                    "Bật / tắt tự xuống dòng mềm trong khung Soạn thảo",
                                    self.word_wrap,
                                    ac,
                                    self.dark,
                                    is_sepia(),
                                )
                                .clicked()
                                {
                                    toggle_wrap = true;
                                }
                                let m_lbl = if self.math_mode_latex { "LaTeX" } else { "MathType" };
                                let m_col = if self.math_mode_latex { AMBER } else { ac };
                                if ui_tokens::ghost_pill_btn(
                                    ui,
                                    m_lbl,
                                    "Chuyển chế độ hiển thị công thức MathType / LaTeX cho tệp này (Alt+M)",
                                    true,
                                    m_col,
                                    self.dark,
                                    is_sepia(),
                                )
                                .clicked()
                                {
                                    toggle_math = true;
                                }
                            });
                        } else if !self.status.is_empty() {
                            ui.label(&self.status);
                        }
                    });
                });
            if toggle_math {
                self.set_math_mode_latex(!self.math_mode_latex);
            }
            if toggle_wrap {
                self.word_wrap = !self.word_wrap;
                self.persist_session();
            }
            if toggle_sync {
                self.sync_scroll = !self.sync_scroll;
                self.persist_session();
            }
            match zoom_delta {
                1 => { let z = self.zoom + 0.1; self.set_zoom(ctx, z); }
                -1 => { let z = self.zoom - 0.1; self.set_zoom(ctx, z); }
                2 => self.set_zoom(ctx, 1.0),
                _ => {}
            }
        }

        // ---- thanh tim kiem & thay the gọn o phia tren ----
        if self.find_open {
            let (cur_m, tot_m) = self.find_match_count();
            egui::TopBottomPanel::top("findbar")
                .frame(
                    egui::Frame::default()
                        .fill(chrome_fill(self.dark))
                        .stroke(egui::Stroke::new(1.0_f32, border_color(self.dark)))
                        .inner_margin(egui::Margin::symmetric(12.0, 5.0)),
                )
                .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(6.0, 4.0);
                    ui.label(RichText::new("Tìm:").size(12.5).color(ui.visuals().weak_text_color()));
                    let resp = ui.add(egui::TextEdit::singleline(&mut self.find_text).hint_text("Nhập từ khóa…").desired_width(180.0));
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        self.do_find_next(ctx);
                    }
                    ui.label(RichText::new(format!("{cur_m}/{tot_m}")).font(FontId::monospace(12.0)).color(ui.visuals().weak_text_color()));
                    if ui.button("↑").on_hover_text("Kết quả trước").clicked() {
                        self.do_find_prev(ctx);
                    }
                    if ui.button("↓").on_hover_text("Kết quả tiếp (Enter)").clicked() {
                        self.do_find_next(ctx);
                    }
                    vsep(ui);
                    ui.label(RichText::new("Thay:").size(12.5).color(ui.visuals().weak_text_color()));
                    ui.add(egui::TextEdit::singleline(&mut self.replace_text).hint_text("Thay bằng…").desired_width(160.0));
                    if ui.button("Thay").clicked() {
                        self.replace_next(ctx);
                    }
                    if ui.button("Tất cả").clicked() {
                        self.replace_all();
                    }
                    if ui.button("×").on_hover_text("Đóng tìm kiếm (Esc)").clicked() {
                        self.find_open = false;
                    }
                });
            });
        }

        // ---- muc luc (tu sang muc dang doc + thu/mo nhanh H1-H6 + keo chinh do rong) ----
        if self.show_toc && !self.zen_mode {
            let sw = ctx.screen_rect().width();
            let def_toc_w = if self.toc_width > 120.0 {
                self.toc_width.clamp(140.0, (sw * 0.42).clamp(160.0, 460.0))
            } else {
                (sw * 0.22).clamp(160.0, 248.0)
            };
            let pal = ui_tokens::palette(self.dark, is_sepia());
            let toc_out = egui::SidePanel::left("toc")
                .resizable(true)
                .default_width(def_toc_w)
                .width_range(140.0..=(sw * 0.42).clamp(160.0, 460.0))
                .frame(
                    egui::Frame::default()
                        .fill(pal.chrome)
                        .stroke(egui::Stroke::new(1.0_f32, pal.hairline))
                        .inner_margin(egui::Margin::same(10.0)),
                )
                .show(ctx, |ui| {
                    let ac = accent(self.dark);
                    let tab_line_slot = ui.painter().add(egui::Shape::Noop);
                    let mut active_tab_r = egui::Rect::NOTHING;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        for (idx, lbl) in [(0u8, "Mục lục"), (1u8, "Thư mục")] {
                            let sel = self.sidebar_tab == idx;
                            let txt = RichText::new(lbl)
                                .size(12.5)
                                .font(FontId::new(12.5, if sel { egui::FontFamily::Name("InterSemiBold".into()) } else { egui::FontFamily::Proportional }))
                                .color(if sel { pal.ink } else { pal.ink_muted });
                            let r = ui
                                .add(egui::Button::new(txt).frame(false).min_size(egui::vec2(68.0, 26.0)))
                                .on_hover_cursor(egui::CursorIcon::PointingHand);
                            if sel {
                                active_tab_r = r.rect;
                            }
                            if r.clicked() {
                                self.sidebar_tab = idx;
                                self.persist_session();
                            }
                        }
                        if self.sidebar_tab == 0 {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let icon_lbl = if self.toc_all_collapsed { "▸" } else { "▾" };
                                if ui
                                    .add(egui::Button::new(RichText::new(icon_lbl).size(12.0).color(pal.ink_muted)).frame(false).min_size(egui::vec2(22.0, 22.0)))
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .on_hover_text(if self.toc_all_collapsed { "Mở rộng tất cả nhánh" } else { "Thu gọn các mục con" })
                                    .clicked()
                                {
                                    self.toc_all_collapsed = !self.toc_all_collapsed;
                                    self.toc_collapsed.clear();
                                    if self.toc_all_collapsed {
                                        if let Some(doc) = self.docs.get(self.active) {
                                            for (i, e) in doc.toc.iter().enumerate() {
                                                if e.level == 2 {
                                                    self.toc_collapsed.insert(i);
                                                }
                                            }
                                        }
                                    }
                                }
                            });
                        }
                    });
                    if active_tab_r != egui::Rect::NOTHING {
                        let (sx, sw_l) = ui_tokens::smooth_slide(ctx, "sidebar-tab-line", active_tab_r.left() + 6.0, (active_tab_r.width() - 12.0).max(20.0));
                        ui.painter().set(
                            tab_line_slot,
                            egui::Shape::rect_filled(
                                egui::Rect::from_min_size(egui::pos2(sx, active_tab_r.bottom() - 1.0), egui::vec2(sw_l, 2.2)),
                                1.1,
                                ac,
                            ),
                        );
                    }
                    ui_tokens::soft_rule(ui, pal.hairline, 4.0);
                    if self.sidebar_tab == 0 {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.toc_filter)
                                .hint_text("Lọc tiêu đề…")
                                .margin(egui::Margin::symmetric(8.0, 5.0))
                                .desired_width(f32::INFINITY),
                        );
                        ui.add_space(6.0);
                        let q = self.toc_filter.trim().to_lowercase();
                        let mut goto: Option<usize> = None;
                        let mut toggle_branch: Option<usize> = None;
                        let active_off = self.active_toc_off;
                        if let Some(doc) = self.docs.get(self.active) {
                            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                if doc.toc.is_empty() {
                                    ui.add_space(8.0);
                                    ui.label(RichText::new("(Chưa có tiêu đề)").size(12.5).color(pal.ink_subtle));
                                }
                                let mut hide_after_level: u8 = u8::MAX;
                                for (idx, e) in doc.toc.iter().enumerate() {
                                    if e.level <= hide_after_level {
                                        hide_after_level = u8::MAX;
                                    }
                                    let hidden = q.is_empty() && e.level > hide_after_level;
                                    let is_col = self.toc_collapsed.contains(&idx);
                                    if is_col && e.level < hide_after_level {
                                        hide_after_level = e.level;
                                    }
                                    if hidden {
                                        continue;
                                    }
                                    if !q.is_empty() && !e.title.to_lowercase().contains(&q) {
                                        continue;
                                    }
                                    let has_child = doc.toc.get(idx + 1).map_or(false, |nx| nx.level > e.level);
                                    let is_active = active_off == Some(e.char_offset);
                                    let indent = (e.level.saturating_sub(1)) as f32 * 13.0;
                                    // Giu cho nen O PHIA SAU chu (truoc khi ve horizontal) de khong bao gio che mat chu!
                                    let bg_slot = ui.painter().add(egui::Shape::Noop);
                                    let bar_slot = ui.painter().add(egui::Shape::Noop);
                                    let guide_slot = ui.painter().add(egui::Shape::Noop);
                                    let row_resp = ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 3.0;
                                        ui.add_space(indent);
                                        if has_child && q.is_empty() {
                                            let chev = if is_col { "▸" } else { "▾" };
                                            if ui
                                                .add(egui::Button::new(RichText::new(chev).size(10.5).color(pal.ink_subtle)).frame(false).min_size(egui::vec2(14.0, 20.0)))
                                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                                .clicked()
                                            {
                                                toggle_branch = Some(idx);
                                            }
                                        } else {
                                            ui.add_space(14.0);
                                        }
                                        let mut txt = RichText::new(&e.title).size(if e.level == 1 { 12.8 } else { 12.4 });
                                        if e.level == 1 || is_active {
                                            txt = txt.font(FontId::new(if e.level == 1 { 12.8 } else { 12.4 }, egui::FontFamily::Name("InterSemiBold".into())));
                                        }
                                        txt = txt.color(if is_active {
                                            mix(pal.ink, ac, if self.dark { 0.65 } else { 0.45 })
                                        } else if e.level >= 3 {
                                            pal.ink_muted
                                        } else {
                                            pal.ink
                                        });
                                        let r = ui.add(egui::Label::new(txt).truncate().sense(egui::Sense::click()));
                                        let r = r.on_hover_text(&e.title).on_hover_cursor(egui::CursorIcon::PointingHand);
                                        if r.clicked() {
                                            goto = Some(e.char_offset);
                                        }
                                        r
                                    });
                                    let full_r = row_resp.response.rect.expand2(egui::vec2(4.0, 2.0));
                                    if e.level >= 2 {
                                        let gx = full_r.left() + 10.0;
                                        ui.painter().set(
                                            guide_slot,
                                            egui::Shape::line_segment(
                                                [egui::pos2(gx, full_r.top()), egui::pos2(gx, full_r.bottom())],
                                                egui::Stroke::new(1.0_f32, pal.hairline),
                                            ),
                                        );
                                    }
                                    let hov_t = ui_tokens::smooth_hover(
                                        ctx,
                                        egui::Id::new(("toc-row-hov", idx, e.char_offset)),
                                        row_resp.inner.hovered() && !is_active,
                                    );
                                    if is_active {
                                        let act_bg = ac.gamma_multiply(if self.dark { 0.20 } else { 0.11 });
                                        ui.painter().set(bg_slot, egui::Shape::rect_filled(full_r, 6.0, act_bg));
                                        ui.painter().set(
                                            bar_slot,
                                            egui::Shape::rect_filled(
                                                egui::Rect::from_min_size(full_r.left_top(), egui::vec2(3.0, full_r.height())),
                                                1.5,
                                                ac,
                                            ),
                                        );
                                    } else if hov_t > 0.01 {
                                        let hov_bg = ac.gamma_multiply(hov_t * (if self.dark { 0.12 } else { 0.065 }));
                                        ui.painter().set(bg_slot, egui::Shape::rect_filled(full_r, 6.0, hov_bg));
                                    }
                                }
                            });
                        }
                        if let Some(bi) = toggle_branch {
                            if !self.toc_collapsed.remove(&bi) {
                                self.toc_collapsed.insert(bi);
                            }
                        }
                        if let Some(off) = goto {
                            if let Some(doc) = self.docs.get(self.active) {
                                let (doc_id, text) = (doc.id, doc.text.clone());
                                self.goto_char(ctx, doc_id, off, off, &text);
                                self.toc_goto = Some((doc_id, off));
                                self.active_toc_off = Some(off);
                                ctx.data_mut(|d| d.insert_temp(egui::Id::new("preview-scroll-target"), off));
                                ctx.request_repaint();
                            }
                        }
                    } else {
                        let mut pick_tab: Option<usize> = None;
                        let mut open_disk: Option<PathBuf> = None;
                        let mut reveal_dir: Option<PathBuf> = None;
                        let mut create_in_dir: Option<PathBuf> = None;
                        let mut toggle_dir: Option<PathBuf> = None;
                        let mut jump_hit: Option<(PathBuf, usize)> = None;
                        let active_dir = self.docs.get(self.active)
                            .and_then(|d| d.path.as_ref())
                            .and_then(|p| p.parent().map(|x| x.to_path_buf()));
                        let active_path = self.docs.get(self.active).and_then(|d| d.path.clone());
                        ui.add(
                            egui::TextEdit::singleline(&mut self.folder_query)
                                .hint_text("Tìm chữ xuyên thư mục…")
                                .desired_width(f32::INFINITY),
                        );
                        ui.add_space(4.0);
                        let fq = self.folder_query.trim().to_string();
                        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                            if !fq.is_empty() {
                                if let Some(dir) = &active_dir {
                                    let hits = workspace::search_in_folder(dir, &fq, 80);
                                    ui.label(RichText::new(format!("KẾT QUẢ ({})", hits.len())).size(11.0).color(ui.visuals().weak_text_color()));
                                    ui.add_space(3.0);
                                    if hits.is_empty() {
                                        ui.label(RichText::new("Không tìm thấy kết quả phù hợp.").small().color(ui.visuals().weak_text_color()));
                                    }
                                    for h in hits {
                                        egui::Frame::default()
                                            .fill(content_fill(self.dark))
                                            .stroke(egui::Stroke::new(1.0_f32, border_color(self.dark)))
                                            .rounding(egui::Rounding::same(6.0))
                                            .inner_margin(egui::Margin::symmetric(7.0, 5.0))
                                            .show(ui, |ui| {
                                                let r = ui.add(
                                                    egui::Label::new(
                                                        RichText::new(format!("{} · dòng {}", h.rel_name, h.line))
                                                            .size(11.5)
                                                            .strong()
                                                            .color(accent(self.dark)),
                                                    )
                                                    .truncate()
                                                    .sense(egui::Sense::click()),
                                                );
                                                let s = ui.add(
                                                    egui::Label::new(RichText::new(&h.snippet).font(FontId::monospace(11.0)).color(ui.visuals().weak_text_color()))
                                                        .truncate()
                                                        .sense(egui::Sense::click()),
                                                );
                                                if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() || s.clicked() {
                                                    jump_hit = Some((h.path.clone(), h.line));
                                                }
                                            });
                                        ui.add_space(3.0);
                                    }
                                } else {
                                    ui.label(RichText::new("Mở một tệp trên đĩa để tìm xuyên thư mục.").small().color(ui.visuals().weak_text_color()));
                                }
                            } else {
                                ui.label(RichText::new("ĐANG MỞ").size(11.0).color(ui.visuals().weak_text_color()));
                                ui.add_space(3.0);
                                for (i, d) in self.docs.iter().enumerate() {
                                    let sel = i == self.active;
                                    let base = d.path.as_ref()
                                        .and_then(|p| p.file_name().map(|f| f.to_string_lossy().into_owned()))
                                        .unwrap_or_else(|| "Tài liệu mới".into());
                                    let name = if d.pinned { format!("📌 {base}") } else { base };
                                    let full = d.path.as_ref().map(|p| p.display().to_string()).unwrap_or_default();
                                    let mut txt = RichText::new(name).size(12.5);
                                    if sel {
                                        txt = txt.strong().color(accent(self.dark));
                                    }
                                    if ui.selectable_label(sel, txt).on_hover_text(full).clicked() {
                                        pick_tab = Some(i);
                                    }
                                }
                                if let Some(dir) = &active_dir {
                                    ui.add_space(10.0);
                                    let dname = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "THƯ MỤC".into());
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(format!("CÂY THƯ MỤC · {dname}")).size(11.0).color(ui.visuals().weak_text_color()));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if ui.add(egui::Button::new(RichText::new("↗").size(11.5)).frame(false).min_size(egui::vec2(18.0, 18.0)))
                                                .on_hover_text("Mở thư mục trong Explorer").clicked()
                                            {
                                                reveal_dir = Some(dir.clone());
                                            }
                                            if ui.add(egui::Button::new(RichText::new("+").size(12.5)).frame(false).min_size(egui::vec2(18.0, 18.0)))
                                                .on_hover_text("Tạo tệp .md mới trong thư mục này").clicked()
                                            {
                                                create_in_dir = Some(dir.clone());
                                            }
                                        });
                                    });
                                    ui.add_space(3.0);
                                    let mut rows = Vec::new();
                                    workspace::build_folder_tree(dir, &self.tree_expanded, 0, &mut rows);
                                    for row in rows {
                                        ui.horizontal(|ui| {
                                            ui.add_space(row.depth as f32 * 13.0);
                                            if row.is_dir {
                                                let exp = self.tree_expanded.contains(&row.path);
                                                let lbl = if exp { format!("▾ {}", row.name) } else { format!("▸ {}", row.name) };
                                                if ui.selectable_label(false, RichText::new(lbl).size(12.5).strong()).clicked() {
                                                    toggle_dir = Some(row.path.clone());
                                                }
                                            } else {
                                                let is_cur = active_path.as_ref().map_or(false, |ap| same_path(ap, &row.path));
                                                let mut txt = RichText::new(&row.name).size(12.5);
                                                if is_cur {
                                                    txt = txt.strong().color(accent(self.dark));
                                                }
                                                if ui.selectable_label(is_cur, txt).on_hover_text(row.path.display().to_string()).clicked() {
                                                    open_disk = Some(row.path.clone());
                                                }
                                            }
                                        });
                                    }
                                }
                            }
                        });
                        if let Some(i) = pick_tab {
                            self.switch_to_tab(i);
                            self.persist_session();
                        }
                        if let Some(p) = open_disk {
                            self.open_path(&p);
                        }
                        if let Some(d) = reveal_dir {
                            workspace::reveal_in_explorer(&d);
                        }
                        if let Some(d) = create_in_dir {
                            let mut k = 1u32;
                            let mut np = d.join(format!("ghi-chu-{k}.md"));
                            while np.exists() {
                                k += 1;
                                np = d.join(format!("ghi-chu-{k}.md"));
                            }
                            if std::fs::write(&np, "# Tài liệu mới\n\n").is_ok() {
                                self.open_path(&np);
                                self.status = format!("Đã tạo tệp: {}", np.display());
                            }
                        }
                        if let Some(d) = toggle_dir {
                            if !self.tree_expanded.remove(&d) {
                                self.tree_expanded.insert(d);
                            }
                        }
                        if let Some((p, ln)) = jump_hit {
                            self.open_path(&p);
                            self.goto_line(ln);
                        }
                    }
                });
            let new_tw = toc_out.response.rect.width();
            if new_tw >= 140.0 && (new_tw - self.toc_width).abs() > 2.0 {
                self.toc_width = new_tw;
            }
        }

        // ---- vung chinh: editor / preview ----
        let mut preview_actions: Vec<PreviewAction> = Vec::new();
        let show_editor = matches!(self.view, ViewMode::Edit | ViewMode::Split);
        let show_preview = matches!(self.view, ViewMode::Preview | ViewMode::Split);

        let modal_open = self.cmd_open || self.dialog.is_some() || self.close_req.is_some();
        let active_editor_id = self.docs.get(self.active).map(|d| egui::Id::new(("md-editor", d.id)));
        let focused_id = ctx.memory(|m| m.focused());
        let editor_focused = active_editor_id.is_some() && focused_id == active_editor_id;
        let other_input_focused = ctx.wants_keyboard_input() && !editor_focused;
        let nav_action = detect_nav_action(ctx, editor_focused, modal_open || other_input_focused);
        let (ed_nav, pv_nav) = if show_editor && (!show_preview || editor_focused) {
            (nav_action, None)
        } else if show_preview {
            (None, nav_action)
        } else {
            (None, None)
        };

        let editor_ui = |app: &mut App, ui: &mut egui::Ui| {
            let Some(active_id) = app.docs.get(app.active).map(|d| d.id) else { return };
            // Co chu de layouter biet co chu hien tai (zoom noi dung)
            ui.ctx().data_mut(|d| {
                d.insert_temp(egui::Id::new("md-editor-font"), 13.5 * app.zoom);
                d.insert_temp(egui::Id::new("md-editor-wrap"), app.word_wrap);
            });
            // Lenh nhay (TOC / tim kiem) cho tab dang mo, neu co
            let mut pending_range: Option<(usize, usize)> = None;
            if let Some((id, from, to)) = app.find_goto {
                if id == active_id {
                    pending_range = Some((from, to));
                    app.find_goto = None;
                }
            }
            if let Some((id, off)) = app.toc_goto {
                if id == active_id {
                    pending_range = Some((off, off));
                    app.toc_goto = None;
                }
            }
            let mut scroll_y: Option<f32> = None;
            if let Some((from, to)) = pending_range {
                if let Some(doc) = app.docs.get(app.active) {
                    let text = doc.text.clone();
                    let line_no = text.chars().take(from).filter(|&c| c == '\n').count();
                    scroll_y = Some((line_no as f32 * 18.0 * app.zoom - 120.0).max(0.0));
                    app.goto_char(ui.ctx(), active_id, from, to, &text);
                }
            }
            let ez = app.zoom;
            let mut menu_goto: Option<(usize, usize)> = None;
            let ed_wrap = app.word_wrap;
            let (applied_ed_y, suppress_pv_sync) = if let Some(y) = scroll_y {
                (Some(y), true)
            } else if let Some(y) = app.pending_ed_y.take() {
                (Some(y), false)
            } else if let Some(r) = app.pending_ed_ratio.take() {
                (Some((r * app.ed_max_y).max(0.0)), true)
            } else {
                (None, false)
            };
            let mut ed_scroll_res: Option<(f32, f32, f32)> = None;
            let mut ed_next_y: Option<f32> = None;
            {
                let Some(doc) = app.docs.get_mut(app.active) else { return };
                let saved_sel = (doc.sel_start, doc.sel_end);
                let total_chars = doc.text.chars().count();
                let line_count = doc.text.matches('\n').count() + 1;
                let cur_line = doc
                    .text
                    .chars()
                    .take(doc.cursor_char.min(total_chars))
                    .filter(|&c| c == '\n')
                    .count()
                    + 1;
                let view_h = ui.available_height().max(60.0);
                let view_w = ui.available_width();
                let mono = FontId::monospace(13.5 * ez);
                let probe = ui.painter().layout_no_wrap("0".to_string(), mono.clone(), Color32::WHITE);
                let row_h = probe.size().y.max(1.0);
                let digits = line_count.to_string().len().max(2);
                let gw = probe.size().x * digits as f32 + 16.0;
                let mut scroll = egui::ScrollArea::new([!ed_wrap, true])
                    .id_salt(("editor-scroll", active_id))
                    .max_height(view_h)
                    .auto_shrink([false, false]);
                if let Some(y) = applied_ed_y {
                    scroll = scroll.scroll_offset(egui::Vec2::new(0.0, y));
                }
                let mut gutter: Option<(Arc<egui::Galley>, egui::Pos2)> = None;
                let mut te_nav_state = None;
                ui.allocate_ui_with_layout(
                    egui::vec2(view_w, view_h),
                    egui::Layout::left_to_right(egui::Align::TOP),
                    |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    // cot so dong: dung yen ben trai, KHONG cuon ngang theo noi dung
                    let (gre, _) = ui.allocate_exact_size(egui::vec2(gw, view_h), egui::Sense::hover());
                    ui.painter().rect_filled(gre, egui::Rounding::same(6.0), ui.visuals().faint_bg_color);
                    let scroll_out = scroll.show(ui, |ui| {
                        // ---- khung soan thao ----
                        let sec_click = ui.input(|i| i.pointer.secondary_clicked());
                        let mut layouter_fn = editor_layouter;
                        // lap day chieu cao khung nhin: bam vao vung trong phia duoi van dat con tro
                        let rows = line_count.max((view_h / row_h).ceil() as usize + 1);
                        let te = egui::TextEdit::multiline(&mut doc.text)
                            .id(egui::Id::new(("md-editor", active_id)))
                            .font(FontId::monospace(13.5 * ez))
                            .layouter(&mut layouter_fn)
                            .frame(false)
                            .margin(egui::Margin::symmetric(6.0, 4.0))
                            .desired_rows(rows)
                            .desired_width((view_w - gw - 30.0).max(120.0))
                            .code_editor();
                        let out = te.show(ui);
                        if out.response.changed() {
                            doc.maybe_snapshot_typing();
                        }
                        if let Some(range) = out.cursor_range {
                            let a = range.primary.ccursor.index;
                            let b = range.secondary.ccursor.index;
                            doc.cursor_char = a;
                            doc.sel_start = a.min(b);
                            doc.sel_end = a.max(b);
                        }
                        // egui tu xoa vung chon khi bam chuot phai (de mo menu) ->
                        // khoi phuc lai vung chon truoc do: vung chon hien lai sau
                        // menu (qua find_goto) va cac muc menu tac dung dung vung ay
                        if sec_click && saved_sel.0 < saved_sel.1 {
                            let (a, b) = saved_sel;
                            doc.sel_start = a;
                            doc.sel_end = b;
                            doc.cursor_char = b;
                            menu_goto = Some((a, b));
                        }
                        // ---- menu chuot phai ----
                        let mut act: Option<MenuAct> = None;
                        out.response.context_menu(|ui| {
                            ui.set_min_width(190.0);
                            ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), |ui| {
                            if ui.button("Cắt").clicked() { act = Some(MenuAct::Cut); ui.close_menu(); }
                            if ui.button("Sao chép").clicked() { act = Some(MenuAct::Copy); ui.close_menu(); }
                            if ui.button("Dán").clicked() { act = Some(MenuAct::Paste); ui.close_menu(); }
                            if ui.button("Chọn tất cả").clicked() { act = Some(MenuAct::SelectAll); ui.close_menu(); }
                            ui.separator();
                            if ui.button("Đậm").clicked() { act = Some(MenuAct::Fmt(FmtKind::Bold)); ui.close_menu(); }
                            if ui.button("Nghiêng").clicked() { act = Some(MenuAct::Fmt(FmtKind::Italic)); ui.close_menu(); }
                            if ui.button("Gạch ngang chữ").clicked() { act = Some(MenuAct::Fmt(FmtKind::Strike)); ui.close_menu(); }
                            if ui.button("Code trong dòng").clicked() { act = Some(MenuAct::Fmt(FmtKind::Code)); ui.close_menu(); }
                            if ui.button("Chèn liên kết").clicked() { act = Some(MenuAct::Fmt(FmtKind::Link)); ui.close_menu(); }
                            });
                        });
                        if let Some(act) = act {
                            match act {
                                MenuAct::Copy => {
                                    let (a, b) = sel_text(doc);
                                    if a < b {
                                        ui.ctx().copy_text(slice_chars(&doc.text, a, b));
                                    }
                                }
                                MenuAct::Cut => {
                                    let (a, b) = sel_text(doc);
                                    if a < b {
                                        ui.ctx().copy_text(slice_chars(&doc.text, a, b));
                                        replace_char_range(&mut doc.text, a, b, "");
                                        doc.sel_start = a;
                                        doc.sel_end = a;
                                        doc.cursor_char = a;
                                        menu_goto = Some((a, a));
                                    }
                                }
                                MenuAct::Paste => {
                                    if let Ok(mut cb) = arboard::Clipboard::new() {
                                        if let Ok(txt) = cb.get_text() {
                                            let (a, b) = sel_text(doc);
                                            let n = txt.chars().count();
                                            replace_char_range(&mut doc.text, a, b, &txt);
                                            doc.sel_start = a + n;
                                            doc.sel_end = a + n;
                                            doc.cursor_char = a + n;
                                            menu_goto = Some((a + n, a + n));
                                        }
                                    }
                                }
                                MenuAct::SelectAll => {
                                    let n = doc.text.chars().count();
                                    doc.sel_start = 0;
                                    doc.sel_end = n;
                                    doc.cursor_char = n;
                                    menu_goto = Some((0, n));
                                }
                                MenuAct::Fmt(kind) => {
                                    let (a, b) = fmt_apply_doc(doc, kind);
                                    doc.sel_start = a;
                                    doc.sel_end = b;
                                    doc.cursor_char = b;
                                    menu_goto = Some((a, b));
                                }
                            }
                        }
                        gutter = Some((out.galley.clone(), out.galley_pos));
                        te_nav_state = Some((
                            out.galley.clone(),
                            out.cursor_range,
                            out.state.clone(),
                            out.response.id,
                            out.response.has_focus(),
                        ));
                    });
                    let cur_ed_y = scroll_out.state.offset.y;
                    let ed_view_h = scroll_out.inner_rect.height();
                    let ed_scrollable = (scroll_out.content_size.y - ed_view_h).max(0.0);
                    let ed_max = ed_scrollable.max(1.0);
                    if let Some(act) = ed_nav {
                        if let Some((galley, cursor_range, mut st, te_id, has_focus)) = te_nav_state.take() {
                            let target_y = if has_focus {
                                let (ny, new_idx) = compute_editor_nav_target(
                                    act,
                                    cur_ed_y,
                                    ed_scrollable,
                                    ed_view_h,
                                    row_h,
                                    &galley,
                                    cursor_range,
                                    total_chars,
                                );
                                st.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(new_idx))));
                                st.store(ui.ctx(), te_id);
                                doc.cursor_char = new_idx;
                                doc.sel_start = new_idx;
                                doc.sel_end = new_idx;
                                ny
                            } else {
                                compute_scroll_target_y(act, cur_ed_y, ed_scrollable, ed_view_h, row_h * 2.0)
                            };
                            ed_next_y = Some(target_y);
                        }
                    }
                    ed_scroll_res = Some((cur_ed_y, ed_max, ed_scrollable));
                    // ---- ve so dong + to sang dong hien tai (smart edit) ----
                    if let Some((galley, gpos)) = gutter.take() {
                        let painter = ui.painter_at(gre);
                        let bg_painter = ui.painter();
                        let mut line_no = 1usize;
                        let mut prev_nl = true;
                        for row in galley.rows.iter() {
                            if !prev_nl {
                                // dong hien thi nay la phan noi tiep (khong xay ra khi tat wrap)
                                prev_nl = row.ends_with_newline;
                                continue;
                            }
                            let y = gpos.y + row.rect.center().y;
                            if y >= gre.top() - row_h && y <= gre.bottom() + row_h {
                                if line_no == cur_line && app.smart_edit {
                                    let hl_col = if app.dark {
                                        egui::Color32::from_rgba_unmultiplied(96, 165, 250, 18)
                                    } else if is_sepia() {
                                        egui::Color32::from_rgba_unmultiplied(146, 64, 14, 14)
                                    } else {
                                        egui::Color32::from_rgba_unmultiplied(37, 99, 235, 13)
                                    };
                                    bg_painter.rect_filled(
                                        egui::Rect::from_min_max(
                                            egui::pos2(gre.left(), gpos.y + row.rect.top()),
                                            egui::pos2(gre.left() + view_w, gpos.y + row.rect.bottom()),
                                        ),
                                        0.0,
                                        hl_col,
                                    );
                                }
                                let col = if line_no == cur_line {
                                    accent(app.dark)
                                } else {
                                    ui.visuals().weak_text_color()
                                };
                                painter.text(
                                    egui::pos2(gre.right() - 8.0, y),
                                    egui::Align2::RIGHT_CENTER,
                                    format!("{}", line_no),
                                    mono.clone(),
                                    col,
                                );
                            }
                            line_no += 1;
                            prev_nl = row.ends_with_newline;
                        }
                    }
                    });
            }
            if let Some((ed_y, ed_max, ed_scrollable)) = ed_scroll_res {
                app.ed_max_y = ed_max;
                app.ed_scrollable_y = ed_scrollable;
                if !suppress_pv_sync && app.sync_scroll && matches!(app.view, ViewMode::Split) && (ed_y - app.ed_last_y).abs() > 0.5 {
                    app.pending_pv_ratio = Some((ed_y / ed_max).clamp(0.0, 1.0));
                    ui.ctx().request_repaint();
                }
                app.ed_last_y = ed_y;
            }
            if let Some(ny) = ed_next_y {
                app.pending_ed_y = Some(ny);
                if app.sync_scroll && matches!(app.view, ViewMode::Split) {
                    if let Some(act) = ed_nav {
                        if matches!(act, NavAction::Top | NavAction::Bottom) && (ny - app.ed_last_y).abs() <= 0.5 {
                            app.pending_pv_ratio = Some(if act == NavAction::Top { 0.0 } else { 1.0 });
                        }
                    }
                }
                ui.ctx().request_repaint();
            }
            if let Some((a, b)) = menu_goto {
                app.find_goto = Some((active_id, a, b));
            }
        };

        if show_editor && show_preview {
            let avail_w = ctx.available_rect().width();
            let def_split_w = if self.split_width > 180.0 {
                self.split_width.clamp(180.0, (avail_w - 220.0).max(220.0))
            } else {
                (avail_w * 0.5).clamp(220.0, 680.0)
            };
            let ed_out = egui::SidePanel::left("editor-panel")
                .resizable(true)
                .default_width(def_split_w)
                .width_range(180.0..=(avail_w - 220.0).max(220.0))
                .frame(
                    egui::Frame::default()
                        .fill(content_fill(self.dark))
                        .inner_margin(egui::Margin::same(8.0))
                        .stroke(egui::Stroke::new(1.0_f32, border_color(self.dark))),
                )
                .show(ctx, |ui| {
                    editor_ui(self, ui);
                });
            let new_sw = ed_out.response.rect.width();
            if new_sw >= 180.0 && (new_sw - self.split_width).abs() > 2.0 {
                self.split_width = new_sw;
            }
        }

        let central_bg = if show_preview { canvas_fill(self.dark) } else { content_fill(self.dark) };
        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(central_bg).inner_margin(egui::Margin::same(0.0)))
            .show(ctx, |ui| {
            if show_editor && !show_preview {
                editor_ui(self, ui);
            } else if show_preview {
                let info = self.docs.get(self.active).map(|doc| {
                    (
                        doc.path
                            .as_ref()
                            .and_then(|p| p.parent().map(|x| x.to_path_buf()))
                            .unwrap_or_else(|| PathBuf::from(".")),
                        doc.ast.clone(),
                        doc.path.is_none() && doc.text.trim().is_empty(),
                    )
                });
                if let Some((doc_dir, ast, empty_start)) = info {
                    if empty_start {
                        self.ui_start_page(ui, pv_nav);
                        return;
                    }
                    let active_doc_id = self.docs.get(self.active).map(|d| d.id).unwrap_or(0);
                    let pv_scroll_id = ui.make_persistent_id(("preview-scroll", active_doc_id));
                    let mut pv_scroll = egui::ScrollArea::vertical()
                        .id_salt(("preview-scroll", active_doc_id))
                        .auto_shrink([false, false]);
                    let synced_from_ed = if let Some(r) = self.pending_pv_ratio.take() {
                        let target_y = (r * self.pv_max_y).max(0.0);
                        pv_scroll = pv_scroll.scroll_offset(egui::Vec2::new(0.0, target_y));
                        true
                    } else if let Some(act) = pv_nav {
                        let cur_y = egui::scroll_area::State::load(ctx, pv_scroll_id)
                            .map(|s| s.offset.y)
                            .unwrap_or(self.pv_last_y);
                        let view_h = ui.available_height().max(60.0);
                        let target_y = compute_scroll_target_y(act, cur_y, self.pv_scrollable_y, view_h, 48.0);
                        pv_scroll = pv_scroll.scroll_offset(egui::Vec2::new(0.0, target_y));
                        false
                    } else {
                        false
                    };
                    // Truyen tuy chon cong thuc & code wrap & font doc vao ctx.data cho render_blocks
                    let (math_ov, code_ov) = self
                        .docs
                        .get(self.active)
                        .map(|d| (d.math_overrides.clone(), d.code_wrap_overrides.clone()))
                        .unwrap_or_default();
                    let math_latex_flag = self.math_mode_latex;
                    let rfont = reading_font_family(&self.reading_font);
                    ctx.data_mut(|d| {
                        d.insert_temp(egui::Id::new("md-math-latex"), math_latex_flag);
                        d.insert_temp(egui::Id::new("md-math-overrides"), math_ov);
                        d.insert_temp(egui::Id::new("md-code-wrap-overrides"), code_ov);
                        d.insert_temp(egui::Id::new("md-task-counter"), 0usize);
                        d.remove::<Vec<u64>>(egui::Id::new("md-math-toggle-req"));
                        d.remove::<Vec<u64>>(egui::Id::new("md-code-wrap-req"));
                        d.remove::<Vec<(usize, f32)>>(egui::Id::new("preview-heading-ys"));
                    });
                    // Do be rong khung nhin BEN NGOAI ScrollArea; theo muc do rong da chon
                    let pv = compute_preview_layout_mode(ui.available_width(), &self.page_width);
                    let pv_out = pv_scroll.show(ui, |ui| {
                            ui.style_mut().text_styles.insert(egui::TextStyle::Body, FontId::new(14.5, rfont.clone()));
                            ui.set_width(pv.viewport_w);
                            ui.set_max_width(pv.viewport_w);
                            let pal = ui_tokens::palette(self.dark, is_sepia());
                            egui::Frame::default()
                                .fill(pal.paper)
                                .stroke(egui::Stroke::new(1.0_f32, pal.hairline))
                                .shadow(ui_tokens::paper_shadow(self.dark, is_sepia()))
                                .rounding(egui::Rounding::same(14.0))
                                .outer_margin(egui::Margin { left: pv.outer_m, right: pv.outer_m, top: 16.0, bottom: 26.0 })
                                .inner_margin(egui::Margin::symmetric(pv.pad_x, 28.0))
                                .show(ui, |ui| {
                                    ui.set_width(pv.inner_w);
                                    ui.set_max_width(pv.inner_w);
                                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                                    let mut seed = 1u64;
                                    render_blocks(ui, &ast, &doc_dir, &mut preview_actions, &mut seed, &mut self.img_cache, self.zoom, false);
                                });
                        });
                    // Xu ly yeu cau chuyen doi MathType/LaTeX hoac ngat dong code block cuc bo
                    let math_reqs: Option<Vec<u64>> = ctx.data_mut(|d| {
                        let v = d.get_temp::<Vec<u64>>(egui::Id::new("md-math-toggle-req"));
                        d.remove::<Vec<u64>>(egui::Id::new("md-math-toggle-req"));
                        v
                    });
                    let code_reqs: Option<Vec<u64>> = ctx.data_mut(|d| {
                        let v = d.get_temp::<Vec<u64>>(egui::Id::new("md-code-wrap-req"));
                        d.remove::<Vec<u64>>(egui::Id::new("md-code-wrap-req"));
                        v
                    });
                    if let Some(doc) = self.docs.get_mut(self.active) {
                        if let Some(reqs) = math_reqs {
                            for mid in reqs {
                                if !doc.math_overrides.remove(&mid) {
                                    doc.math_overrides.insert(mid);
                                }
                            }
                            ctx.request_repaint();
                        }
                        if let Some(reqs) = code_reqs {
                            for cid in reqs {
                                if !doc.code_wrap_overrides.remove(&cid) {
                                    doc.code_wrap_overrides.insert(cid);
                                }
                            }
                            ctx.request_repaint();
                        }
                    }
                    // Cap nhat muc luc dang sang theo vi tri cuon
                    let h_ys: Vec<(usize, f32)> = ctx.data(|d| d.get_temp(egui::Id::new("preview-heading-ys"))).unwrap_or_default();
                    if !h_ys.is_empty() {
                        let threshold = pv_out.inner_rect.top() + 90.0;
                        let mut cur_off = h_ys[0].0;
                        for (off, hy) in h_ys {
                            if hy <= threshold {
                                cur_off = off;
                            }
                        }
                        self.active_toc_off = Some(cur_off);
                    }
                    let pv_y = pv_out.state.offset.y;
                    let pv_scrollable = (pv_out.content_size.y - pv_out.inner_rect.height()).max(0.0);
                    let pv_max = pv_scrollable.max(1.0);
                    self.pv_scrollable_y = pv_scrollable;
                    self.pv_max_y = pv_max;
                    if !synced_from_ed && self.sync_scroll && matches!(self.view, ViewMode::Split) && (pv_y - self.pv_last_y).abs() > 0.5 {
                        self.pending_ed_ratio = Some((pv_y / pv_max).clamp(0.0, 1.0));
                        ctx.request_repaint();
                    }
                    self.pv_last_y = pv_y;
                }
            }
        });

        for act in preview_actions {
            match act {
                PreviewAction::OpenUrl(u) => {
                    ctx.open_url(egui::OpenUrl { url: u, new_tab: true });
                }
                PreviewAction::OpenFile(p) => self.open_path(&p),
                PreviewAction::Anchor(a) => self.goto_anchor(ctx, &a),
                PreviewAction::ToggleTask(task_idx) => {
                    if let Some(doc) = self.docs.get_mut(self.active) {
                        if let Some(new_t) = workspace::toggle_nth_task_checkbox(&doc.text, task_idx) {
                            doc.push_undo();
                            doc.text = new_t;
                            doc.push_undo();
                            self.status = "Đã cập nhật trạng thái công việc (Ctrl+Z / ↶ để hoàn tác).".into();
                        }
                    }
                }
                PreviewAction::OpenLightbox { dest, alt } => {
                    self.lightbox = Some((dest, alt, 1.0));
                }
            }
        }

        // ---- Xem thu cong thuc noi (khi con tro trong $...$ / $$...$$ o khung Soan thao) ----
        if self.smart_edit && show_editor && !self.cmd_open && self.dialog.is_none() {
            if let Some(doc) = self.docs.get(self.active) {
                if let Some((src, disp)) = workspace::find_math_at_cursor(&doc.text, doc.cursor_char) {
                    egui::Area::new(egui::Id::new("live-math-tip"))
                        .anchor(egui::Align2::RIGHT_BOTTOM, [-16.0, -34.0])
                        .show(ctx, |ui| {
                            egui::Frame::default()
                                .fill(ui_tokens::palette(self.dark, is_sepia()).elevated)
                                .stroke(egui::Stroke::new(1.0_f32, accent(self.dark).gamma_multiply(0.55)))
                                .shadow(ui_tokens::popover_shadow(self.dark, is_sepia()))
                                .rounding(egui::Rounding::same(12.0))
                                .inner_margin(egui::Margin::symmetric(14.0, 10.0))
                                .show(ui, |ui| {
                                    ui.label(RichText::new("Xem thử công thức").size(10.5).color(accent(self.dark)));
                                    let prev_flag = ctx.data(|d| d.get_temp::<bool>(egui::Id::new("md-math-latex"))).unwrap_or(false);
                                    ctx.data_mut(|d| d.insert_temp(egui::Id::new("md-math-latex"), false));
                                    let mut seed = 900_000u64;
                                    show_math(ui, &src, disp, 15.0, &mut seed);
                                    ctx.data_mut(|d| d.insert_temp(egui::Id::new("md-math-latex"), prev_flag));
                                });
                        });
                }
            }
        }

        // ---- Lightbox phong to anh ----
        if let Some((dest, alt, mut z)) = self.lightbox.clone() {
            let mut keep = true;
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                keep = false;
            }
            let doc_dir = self.docs.get(self.active)
                .and_then(|d| d.path.as_ref())
                .and_then(|p| p.parent().map(|x| x.to_path_buf()))
                .unwrap_or_else(|| PathBuf::from("."));
            let screen = ctx.screen_rect();
            egui::Area::new(egui::Id::new("lightbox-bg"))
                .fixed_pos(screen.min)
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    let (rect, resp) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
                    ui.painter().rect_filled(rect, 0.0, egui::Color32::from_rgba_unmultiplied(10, 14, 24, 210));
                    if resp.clicked() {
                        keep = false;
                    }
                });
            egui::Window::new(format!("Xem ảnh — {alt}"))
                .open(&mut keep)
                .collapsible(false)
                .resizable(true)
                .default_size([screen.width() * 0.82, screen.height() * 0.80])
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        if ui.button("−").clicked() { z = (z - 0.2).max(0.25); }
                        if ui.button(format!("{:.0}%", z * 100.0)).clicked() { z = 1.0; }
                        if ui.button("+").clicked() { z = (z + 0.2).min(4.0); }
                        ui.separator();
                        ui.label(RichText::new(&dest).small().color(ui.visuals().weak_text_color()));
                    });
                    ui.separator();
                    egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                        match image_texture(&mut self.img_cache, ctx, &dest, &doc_dir) {
                            ImgState::Ready(tex) => {
                                let sz = tex.size_vec2();
                                ui.image((tex.id(), sz * z));
                            }
                            ImgState::Loading => { ui.label("Đang tải ảnh…"); }
                            ImgState::Missing => { ui.label("Không tải được ảnh."); }
                        }
                    });
                });
            self.lightbox = if keep { Some((dest, alt, z)) } else { None };
        }

        // ---- Hop thoai doi ten tep (tu menu chuot phai tab) ----
        if let Some((tab_idx, mut new_name)) = self.rename_req.clone() {
            let mut open = true;
            let mut cancel = false;
            let mut do_rename = false;
            egui::Window::new("Đổi tên tệp")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label("Tên tệp mới:");
                    let te = ui.add(egui::TextEdit::singleline(&mut new_name).desired_width(280.0));
                    if ui.input(|i| i.key_pressed(egui::Key::Enter)) && te.has_focus() {
                        do_rename = true;
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.button("Đổi tên").clicked() { do_rename = true; }
                        if ui.button("Hủy").clicked() { cancel = true; }
                    });
                });
            if cancel {
                open = false;
            }
            if do_rename {
                let clean = new_name.trim();
                if !clean.is_empty() && !clean.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']) {
                    if let Some(doc) = self.docs.get_mut(tab_idx) {
                        if let Some(old_path) = doc.path.clone() {
                            if let Some(parent) = old_path.parent() {
                                let np = parent.join(clean);
                                match std::fs::rename(&old_path, &np) {
                                    Ok(()) => {
                                        let old_key = norm_path_key(&old_path);
                                        let new_key = norm_path_key(&np);
                                        if let Some(st) = self.per_file_state.remove(&old_key) {
                                            self.per_file_state.insert(new_key, st);
                                        }
                                        doc.path = Some(np.clone());
                                        self.status = format!("Đã đổi tên thành: {}", np.display());
                                        self.persist_session();
                                    }
                                    Err(e) => self.status = format!("Không đổi tên được: {e}"),
                                }
                            }
                        }
                    }
                } else {
                    self.status = "Tên tệp không hợp lệ.".into();
                }
                self.rename_req = None;
            } else {
                self.rename_req = if open { Some((tab_idx, new_name)) } else { None };
            }
        }

        // ---- hop thoai (sua loi, kiem tra cong thuc, thong ke, tro giup, xuat word, xuat lo) ----
        self.ui_dialogs(ctx);
        self.ui_command_palette(ctx);
        self.ui_export_dialogs(ctx);

        // ---- hop thoai xac nhan dong ----
        if let Some(req) = &self.close_req {
            let is_exit = matches!(req, CloseReq::Exit);
            let mut action: Option<&str> = None;
            egui::Window::new("Chưa lưu thay đổi")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(if is_exit {
                        "Có tài liệu chưa lưu. Bạn muốn làm gì?"
                    } else {
                        "Tài liệu này chưa lưu. Bạn muốn làm gì?"
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Lưu").clicked() {
                            action = Some("save");
                        }
                        if ui.button(if is_exit { "Thoát không lưu" } else { "Đóng không lưu" }).clicked() {
                            action = Some("discard");
                        }
                        if ui.button("Hủy").clicked() {
                            action = Some("cancel");
                        }
                    });
                });
            match action {
                Some("save") => {
                    let req = self.close_req.take().unwrap();
                    match req {
                        CloseReq::Tab(i) => {
                            if self.save_doc(i, false) {
                                self.close_tab_now(i);
                            }
                        }
                        CloseReq::Exit => {
                            let dirty: Vec<usize> = (0..self.docs.len())
                                .filter(|&i| self.docs[i].dirty())
                                .collect();
                            let mut ok = true;
                            for i in dirty {
                                if !self.save_doc(i, false) {
                                    ok = false;
                                    break;
                                }
                            }
                            if ok {
                                self.allow_exit = true;
                                self.persist_session();
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                        }
                    }
                }
                Some("discard") => {
                    let req = self.close_req.take().unwrap();
                    match req {
                        CloseReq::Tab(i) => self.close_tab_now(i),
                        CloseReq::Exit => {
                            self.allow_exit = true;
                            self.persist_session();
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    }
                }
                Some("cancel") => {
                    self.close_req = None;
                }
                _ => {}
            }
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.persist_session();
    }
}


// ---------------------------------------------------------------------- main
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let files: Vec<PathBuf> = args
        .iter()
        .filter(|a| !a.starts_with('-'))
        .map(PathBuf::from)
        .collect();

    // Single-instance: da co cua so dang chay -> day file sang do roi thoat
    if try_forward_to_running_instance(&files) {
        return;
    }
    let ipc_rx = start_ipc_server();

    let session = load_session();
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon-256.png"))
        .expect("icon png hop le");
    let mut vp = egui::ViewportBuilder::default()
        .with_title(APP_TITLE)
        .with_inner_size(session.window_size.unwrap_or([1280.0, 820.0]))
        .with_min_inner_size([720.0, 480.0])
        .with_icon(Arc::new(icon));
    if let Some(pos) = session.window_pos {
        if pos[0] > -2000.0 && pos[1] > -2000.0 && pos[0] < 6000.0 && pos[1] < 4000.0 {
            vp = vp.with_position(pos);
        }
    }
    let options = eframe::NativeOptions {
        viewport: vp,
        ..Default::default()
    };
    let result = eframe::run_native(
        APP_TITLE,
        options,
        Box::new(move |cc| {
            let mut app = App::new(cc, files.clone(), &session);
            app.ipc_rx = ipc_rx;
            Ok(Box::new(app))
        }),
    );
    if let Err(e) = result {
        eprintln!("Markdown Tabs lỗi khởi động: {e}");
    }
}

#[cfg(test)]
mod docx_tests {
    use super::*;

    #[test]
    fn display_math_keeps_double_backslash() {
        let md = "$$\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix}$$\n";
        let blocks = parse_markdown(md);
        let Some(Block::Paragraph(sp)) = blocks.first() else { panic!("{blocks:?}") };
        println!("SPAN: {:?}", sp[0].text);
        assert!(sp[0].text.contains("\\\\"), "mat dau xuong dong: {:?}", sp[0].text);
        let xml = docx::build(&blocks, Path::new("."), "T", "0.5.0").unwrap();
        let mut za = zip::ZipArchive::new(std::io::Cursor::new(xml)).unwrap();
        let mut s = String::new();
        use std::io::Read as _;
        za.by_name("word/document.xml").unwrap().read_to_string(&mut s).unwrap();
        assert_eq!(s.matches("<m:mr>").count(), 2, "ma tran phai co 2 hang: {s}");
    }

    /// Tao file mau day du cac thanh phan -> /tmp/mdt-test.docx (de kiem bang validator schema ISO 29500)
    #[test]
    fn build_docx_sample() {
        let md = "# Tiêu đề lớn\n\nĐoạn có **đậm**, *nghiêng*, ~~gạch~~ và `code` cùng [liên kết](https://example.com/tiếng việt?a=1&b=2) và \u{1}ký tự lạ\u{B}.\n\n## Mục nhỏ\n\n- việc một\n  - con a\n    - cháu\n  - con b\n- việc hai\n\n1. bước một\n   1. bước nhỏ\n2. bước hai\n\n- [x] đã xong\n- [ ] chưa xong\n\n> Trích dẫn quan trọng\n\n```rust\nlet x = 1;\n\n\tlet y = 2;\n```\n\n| Cột A | Cột B | C |\n|---|---|---|\n| 1 | $x^2$ | |\n| 3 | **4** |\n\n![Logo](icon-256.png)\n\nCông thức dòng $\\frac{a}{b}+\\sqrt[3]{x_i}-\\sum_{i=1}^{n} i$ rồi:\n\n$$x = \\frac{-b \\pm \\sqrt{b^2-4ac}}{2a}$$\n\n$$\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix} = \\int_0^1 \\lim_{x\\to 0} \\vec{F}\\,dx \\left( \\frac{1}{2} \\right)$$\n\n---\n\n<div>html</div>\n";
        let ast = parse_markdown(md);
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
        let bytes = docx::build(&ast, &dir, "Mau", "0.5.0").expect("build docx");
        assert!(bytes.len() > 3000, "docx qua nho: {}", bytes.len());
        let out = std::env::var("MDT_OUT").unwrap_or_else(|_| std::env::temp_dir().join("mdt-test.docx").to_string_lossy().into_owned());
        std::fs::write(out, &bytes).unwrap();
        let mut za = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        let names: Vec<String> = za.file_names().map(|s| s.to_string()).collect();
        for need in ["[Content_Types].xml", "word/document.xml", "word/numbering.xml", "word/settings.xml", "docProps/core.xml", "word/media/image1.png"] {
            assert!(names.iter().any(|n| n == need), "thieu {need}: {names:?}");
        }
        use std::io::Read as _;
        let mut doc_xml = String::new();
        za.by_name("word/document.xml").unwrap().read_to_string(&mut doc_xml).unwrap();
        assert!(doc_xml.contains("<w:numId "), "numPr phai dung numId");
        assert!(!doc_xml.contains("<w:num "), "khong duoc con <w:num>");
        assert!(doc_xml.contains("<m:oMathPara>"));
        assert!(!doc_xml.contains('\u{1}'));
    }

    #[test]
    fn currency_dollars_not_parsed_as_inline_math() {
        let md = "Gia ($0,777) ma nhan Intel doi cu chay QE khong nhanh hon ($0,726).

Phi dia $8,5/thang toi **$0,5361/h**.

Cong thuc that: $x^2 + y^2$ va $1 + 2 = 3$.

$$E = mc^2$$
";
        let blocks = parse_markdown(md);
        // Doan 1 & Doan 2: KHONG duoc co InlineMath gia
        let Some(Block::Paragraph(p1)) = blocks.get(0) else { panic!("{blocks:?}") };
        assert!(p1.iter().all(|s| s.math.is_none()), "p1 co InlineMath gia: {p1:?}");
        let p1_txt: String = p1.iter().map(|s| s.text.as_str()).collect();
        assert!(p1_txt.contains("$0,777") && p1_txt.contains("$0,726"), "mat dau $: {p1_txt}");

        let Some(Block::Paragraph(p2)) = blocks.get(1) else { panic!("{blocks:?}") };
        assert!(p2.iter().all(|s| s.math.is_none()), "p2 co InlineMath gia: {p2:?}");
        assert!(p2.iter().any(|s| s.strong && s.text.contains("$0,5361/h")), "mat dinh dang bold: {p2:?}");

        // Doan 3 & Doan 4: cong thuc that van phai giu nguyen
        let Some(Block::Paragraph(p3)) = blocks.get(2) else { panic!("{blocks:?}") };
        let math_cnt = p3.iter().filter(|s| s.math == Some(false)).count();
        assert_eq!(math_cnt, 2, "cong thuc that bi mat: {p3:?}");

        let Some(Block::Paragraph(p4)) = blocks.get(3) else { panic!("{blocks:?}") };
        assert!(p4.iter().any(|s| s.math == Some(true) && s.text.contains("E = mc^2")), "mat display math: {p4:?}");
    }

    #[test]
    fn preview_layout_never_overflows_viewport() {
        let md = "\
# Tieu de

> Gia ($0,777) ma nhan Intel doi cu chay QE khong nhanh hon ($0,726). Phi dia $8,5/thang toi **$0,5361/h**. Day la doan van rat dai co dau cach day du de kiem tra xuong dong trong khung trich dan sau khi da xuat hien cac gia tri tien te nhieu dau do la.

- Muc danh sach dai voi **chuoi_noi_lien_rat_dai_phan_1_khong_dau_cach**`chuoi_noi_lien_rat_dai_phan_2_khong_dau_cach`va lien ket [tai day](https://example.com/duong-dan-rat-dai-khong-co-dau-cach-de-kiem-tra).

| C1 | C2 | C3 | C4 | C5 | C6 | C7 | C8 | C9 | C10 |
|---|---|---|---|---|---|---|---|---|---|
| aaaaaaaa | bbbbbbbb | cccccccc | dddddddd | eeeeeeee | ffffffff | gggggggg | hhhhhhhh | iiiiiiii | jjjjjjjj |

$$\\sum_{i=1}^{10} x_i + \\frac{a+b+c+d+e+f+g+h+i+j}{1+2+3+4+5+6+7+8+9+10} + \\int_0^1 f(x)\\,dx + \\lim_{n\\to\\infty} a_n = 0$$

Doan cuoi cung phai luon wrap gon trong chieu rong giay, khong bi keo phinh theo cong thuc hay bang phia tren.
";
        let ast = parse_markdown(md);
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        for panel_w in [1400.0_f32, 840.0_f32, 420.0_f32] {
            let mut content_w = 0.0_f32;
            let mut paper_w = 0.0_f32;
            let mut expected_w = 0.0_f32;
            let mut expected_vw = 0.0_f32;
            let mut cache = ImgCache::new();
            let mut actions = Vec::new();
            // Chay 2 frame de ScrollArea on dinh kich thuoc thanh cuon
            for _ in 0..2 {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(panel_w, 900.0))),
                    ..Default::default()
                };
                let _ = ctx.run(raw, |ctx| {
                    egui::CentralPanel::default()
                        .frame(egui::Frame::default().inner_margin(egui::Margin::same(0.0)))
                        .show(ctx, |ui| {
                            let pv = compute_preview_layout(ui.available_width());
                            expected_vw = pv.viewport_w;
                            expected_w = pv.paper_w;
                            let pv_out = egui::ScrollArea::vertical()
                                .id_salt(("test-pv", panel_w as i32))
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    ui.set_width(pv.viewport_w);
                                    ui.set_max_width(pv.viewport_w);
                                    let fr = egui::Frame::default()
                                        .outer_margin(egui::Margin { left: pv.outer_m, right: pv.outer_m, top: 14.0, bottom: 24.0 })
                                        .inner_margin(egui::Margin::symmetric(pv.pad_x, 24.0))
                                        .show(ui, |ui| {
                                            ui.set_width(pv.inner_w);
                                            ui.set_max_width(pv.inner_w);
                                            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                                            let mut seed = 1u64;
                                            render_blocks(ui, &ast, Path::new("."), &mut actions, &mut seed, &mut cache, 1.0, false);
                                        });
                                    paper_w = fr.response.rect.width() - 2.0 * pv.outer_m;
                                });
                            content_w = pv_out.content_size.x;
                        });
                });
            }
            if panel_w >= 1400.0 {
                assert!(
                    paper_w > 1200.0,
                    "panel_w={panel_w}: khung hien thi van bi khoa hep: paper_w={paper_w}"
                );
            }
            assert!(
                paper_w <= expected_w + 2.0,
                "panel_w={panel_w}: trang giay bi phinh: paper_w={paper_w} > expected_w={expected_w}"
            );
            assert!(
                content_w <= expected_vw + 2.0,
                "panel_w={panel_w}: ScrollArea content_w={content_w} > expected_vw={expected_vw}"
            );
        }
    }

    #[test]
    fn table_col_widths_preserve_readability_and_proportions() {
        // 1. Bang bat doi xung (cot ngan Ma/STT + cot mo ta chi tiet dai + cot Anh huong)
        let md_asym = "\
| Ma | Viec | Anh huong |
|---|---|---|
| D1 | **File .cif, so CCDC, dieu kien do X-ray cua 9** | Bang chung cau truc |
| D2 | **Thi nghiem 8 + H2O2 du -> 9?** (theo doi TLC/1H) | Quyet dinh co di tiep \"sequential/step\" hay khong |
| D3 | **Cau truc 5 (TH146):** so do tac gia ve khong con S phoi tri, luan an ghi k2-N,S; mau con tap, 13C yeu, NH 9,06 ppm lech 2 ppm so voi GIAO | Giu hay bo 5 |
| D4 | HRMS goc cua 7, 8, 9 (hien chi co hinh trong LV Hien); m/z cua 8 (LV 653) so voi tinh [M+H]+ 654,125 (C24H23N6O2PtS+, 195Pt); 9: [M+H]+ tinh 670,120, LV 670 | Bang chung thanh phan |
";
        let ast_asym = parse_markdown(md_asym);
        let Some(Block::Table { head, rows, .. }) = ast_asym.first() else {
            panic!("khong parse duoc bang bat doi xung");
        };
        for avail_w in [1300.0_f32, 900.0_f32, 520.0_f32] {
            let cols = compute_table_col_widths(head, rows, avail_w, 1.0);
            assert_eq!(cols.len(), 3);
            let expected_cells = (avail_w - 14.0).max(60.0) - TBL_SPACING_X * 2.0;
            let sum: f32 = cols.iter().sum();
            assert!(
                (sum - expected_cells).abs() < 1.0,
                "avail_w={avail_w}: tong do rong cot ({sum}) != be rong view ({expected_cells})"
            );
            assert!(cols[0] < 65.0, "avail_w={avail_w}: cot Ma bi gian qua rong: {cols:?}");
            assert!(cols[1] > cols[2], "avail_w={avail_w}: cot Viec phai rong hon cot Anh huong: {cols:?}");
        }

        // 2. Bang nhieu cot (10 cot) van auto-resize vua dung be rong view, khong tran / khong cuon ngang
        let md_many = "\
| Diem do | Vi tri (km) | Duong kinh (mm) | Chieu day danh dinh | Chieu day do | Mat kim loai (%) | Ap suat van hanh | MAOP (barg) | He so ERF | Danh gia |
|---|---|---|---|---|---|---|---|---|---|
| P01 | 12,4 | 323,9 | 10,3 | 8,9 | 13,6 | 62,5 | 78,0 | 0,80 | Dat yeu cau |
";
        let ast_many = parse_markdown(md_many);
        let Some(Block::Table { head: mh, rows: mr, .. }) = ast_many.first() else {
            panic!("khong parse duoc bang 10 cot");
        };
        let many_cols = compute_table_col_widths(mh, mr, 480.0, 1.0);
        assert_eq!(many_cols.len(), 10);
        let expected_many = (480.0 - 14.0) - TBL_SPACING_X * 9.0;
        assert!((many_cols.iter().sum::<f32>() - expected_many).abs() < 1.0, "many_cols={many_cols:?}");

        // 3. Auto-resize khi thay doi be rong cua so tu rong -> hep -> rong tren cung Context
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let mut cache = ImgCache::new();
        let mut actions = Vec::new();
        for panel_w in [1360.0_f32, 680.0_f32, 1180.0_f32] {
            let mut tbl_w = 0.0_f32;
            let mut expected_inner = 0.0_f32;
            for _ in 0..2 {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(panel_w, 800.0))),
                    ..Default::default()
                };
                let _ = ctx.run(raw, |ctx| {
                    egui::CentralPanel::default()
                        .frame(egui::Frame::default().inner_margin(egui::Margin::same(0.0)))
                        .show(ctx, |ui| {
                            let pv = compute_preview_layout(ui.available_width());
                            expected_inner = pv.inner_w;
                            let resp = ui.allocate_ui_with_layout(
                                egui::vec2(pv.inner_w, 0.0),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    ui.set_width(pv.inner_w);
                                    ui.set_max_width(pv.inner_w);
                                    let mut seed = 1u64;
                                    render_blocks(ui, &ast_asym, Path::new("."), &mut actions, &mut seed, &mut cache, 1.0, false);
                                },
                            );
                            tbl_w = resp.response.rect.width();
                        });
                });
            }
            assert!(
                (tbl_w - expected_inner).abs() <= 2.0,
                "panel_w={panel_w}: bang khong khop be rong view (tbl_w={tbl_w}, expected={expected_inner})"
            );
        }
    }

    #[test]
    fn nav_key_classification() {
        // Xem truoc / khong focus khung soan thao
        assert_eq!(classify_nav_key(egui::Key::Home, false, false, false, false), Some(NavAction::Top));
        assert_eq!(classify_nav_key(egui::Key::End, false, false, false, false), Some(NavAction::Bottom));
        assert_eq!(classify_nav_key(egui::Key::PageUp, false, false, false, false), Some(NavAction::PageUp));
        assert_eq!(classify_nav_key(egui::Key::PageDown, false, false, false, false), Some(NavAction::PageDown));
        assert_eq!(classify_nav_key(egui::Key::PageUp, true, false, false, false), Some(NavAction::Top));
        assert_eq!(classify_nav_key(egui::Key::PageDown, true, false, false, false), Some(NavAction::Bottom));

        // Khi dang focus khung soan thao: Home/End nhuong cho TextEdit (dau/cuoi dong),
        // PageUp/PageDown va Shift+PageUp/PageDown van hoat dong
        assert_eq!(classify_nav_key(egui::Key::Home, false, false, false, true), None);
        assert_eq!(classify_nav_key(egui::Key::End, false, false, false, true), None);
        assert_eq!(classify_nav_key(egui::Key::PageUp, false, false, false, true), Some(NavAction::PageUp));
        assert_eq!(classify_nav_key(egui::Key::PageDown, false, false, false, true), Some(NavAction::PageDown));
        assert_eq!(classify_nav_key(egui::Key::PageUp, true, false, false, true), Some(NavAction::Top));
        assert_eq!(classify_nav_key(egui::Key::PageDown, true, false, false, true), Some(NavAction::Bottom));

        // To hop Alt/Ctrl+PageUp khong bi chan nham
        assert_eq!(classify_nav_key(egui::Key::PageUp, false, false, true, false), None);
        assert_eq!(classify_nav_key(egui::Key::PageUp, false, true, false, false), None);
    }

    #[test]
    fn scroll_target_calculation() {
        assert_eq!(compute_scroll_target_y(NavAction::Top, 420.0, 1200.0, 400.0, 48.0), 0.0);
        assert_eq!(compute_scroll_target_y(NavAction::Bottom, 420.0, 1200.0, 400.0, 48.0), 1200.0);
        let down = compute_scroll_target_y(NavAction::PageDown, 100.0, 1200.0, 400.0, 48.0);
        assert!((down - 452.0).abs() < 0.01, "down={down}");
        let up = compute_scroll_target_y(NavAction::PageUp, 452.0, 1200.0, 400.0, 48.0);
        assert!((up - 100.0).abs() < 0.01, "up={up}");
        // Tai lieu ngan khong can cuon
        assert_eq!(compute_scroll_target_y(NavAction::Bottom, 0.0, 0.0, 400.0, 48.0), 0.0);
        assert_eq!(compute_scroll_target_y(NavAction::PageDown, 0.0, 0.0, 400.0, 48.0), 0.0);
    }

    #[test]
    fn preview_scroll_keyboard_navigation() {
        let mut md = String::new();
        for i in 1..=120 {
            md.push_str(&format!("## Muc {i}\n\nDoan van thu {i} de kiem tra cuon trang xem truoc.\n\n"));
        }
        let ast = parse_markdown(&md);
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let mut cache = ImgCache::new();
        let mut actions = Vec::new();
        let mut pv_last_y = 0.0_f32;
        let mut pv_scrollable_y = 0.0_f32;

        let mut run_step = |ctx: &egui::Context,
                            key_ev: Option<(egui::Key, bool)>,
                            pv_last_y: &mut f32,
                            pv_scrollable_y: &mut f32| {
            let events = match key_ev {
                Some((key, shift)) => vec![egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers { shift, ..Default::default() },
                }],
                None => vec![],
            };
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 500.0))),
                events,
                ..Default::default()
            };
            let _ = ctx.run(raw, |ctx| {
                let nav = detect_nav_action(ctx, false, false);
                egui::CentralPanel::default().show(ctx, |ui| {
                    let scroll_id = ui.make_persistent_id("test-pv-nav");
                    let mut pv = egui::ScrollArea::vertical()
                        .id_salt("test-pv-nav")
                        .auto_shrink([false, false]);
                    if let Some(act) = nav {
                        let cur_y = egui::scroll_area::State::load(ctx, scroll_id)
                            .map(|s| s.offset.y)
                            .unwrap_or(*pv_last_y);
                        let target_y = compute_scroll_target_y(act, cur_y, *pv_scrollable_y, ui.available_height(), 48.0);
                        pv = pv.scroll_offset(egui::Vec2::new(0.0, target_y));
                    }
                    let out = pv.show(ui, |ui| {
                        let mut seed = 1u64;
                        render_blocks(ui, &ast, Path::new("."), &mut actions, &mut seed, &mut cache, 1.0, false);
                    });
                    *pv_last_y = out.state.offset.y;
                    *pv_scrollable_y = (out.content_size.y - out.inner_rect.height()).max(0.0);
                });
            });
        };

        // 2 frame dau de on dinh kich thuoc noi dung
        run_step(&ctx, None, &mut pv_last_y, &mut pv_scrollable_y);
        run_step(&ctx, None, &mut pv_last_y, &mut pv_scrollable_y);
        assert!(pv_scrollable_y > 1000.0, "pv_scrollable_y={pv_scrollable_y}");
        assert_eq!(pv_last_y, 0.0);

        // PageDown: xuong 1 trang
        run_step(&ctx, Some((egui::Key::PageDown, false)), &mut pv_last_y, &mut pv_scrollable_y);
        assert!(pv_last_y > 300.0 && pv_last_y < pv_scrollable_y, "PageDown y={pv_last_y}");
        let after_pgdn = pv_last_y;

        // Shift+PageDown: xuong tan cung
        run_step(&ctx, Some((egui::Key::PageDown, true)), &mut pv_last_y, &mut pv_scrollable_y);
        assert!((pv_last_y - pv_scrollable_y).abs() < 1.0, "Shift+PageDown y={pv_last_y} max={pv_scrollable_y}");

        // PageUp: len 1 trang
        run_step(&ctx, Some((egui::Key::PageUp, false)), &mut pv_last_y, &mut pv_scrollable_y);
        assert!(pv_last_y < pv_scrollable_y - 200.0, "PageUp y={pv_last_y}");

        // Shift+PageUp: len dau file
        run_step(&ctx, Some((egui::Key::PageUp, true)), &mut pv_last_y, &mut pv_scrollable_y);
        assert_eq!(pv_last_y, 0.0, "Shift+PageUp y={pv_last_y}");

        // End -> tan cung, Home -> dau file
        run_step(&ctx, Some((egui::Key::End, false)), &mut pv_last_y, &mut pv_scrollable_y);
        assert!((pv_last_y - pv_scrollable_y).abs() < 1.0, "End y={pv_last_y} max={pv_scrollable_y}");
        run_step(&ctx, Some((egui::Key::Home, false)), &mut pv_last_y, &mut pv_scrollable_y);
        assert_eq!(pv_last_y, 0.0, "Home y={pv_last_y}");
        let _ = after_pgdn;
    }

    #[test]
    fn editor_page_navigation_moves_cursor_and_scroll() {
        let mut text = String::new();
        for i in 1..=150 {
            text.push_str(&format!("Dong {i:03}: noi dung thu nghiem cuon trang soan thao\n"));
        }
        let total_chars = text.chars().count();
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let te_id = egui::Id::new("test-ed-nav");
        let mut cursor_char = 0usize;
        let mut ed_last_y = 0.0_f32;
        let mut ed_scrollable_y = 0.0_f32;
        let mut pending_ed_y: Option<f32> = None;

        let mut run_step = |ctx: &egui::Context,
                            key_ev: Option<(egui::Key, bool)>,
                            focus_ed: bool,
                            cursor_char: &mut usize,
                            ed_last_y: &mut f32,
                            ed_scrollable_y: &mut f32,
                            pending_ed_y: &mut Option<f32>| {
            let events = match key_ev {
                Some((key, shift)) => vec![egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers { shift, ..Default::default() },
                }],
                None => vec![],
            };
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(700.0, 420.0))),
                events,
                ..Default::default()
            };
            let _ = ctx.run(raw, |ctx| {
                if focus_ed {
                    ctx.memory_mut(|m| m.request_focus(te_id));
                }
                let ed_focused = ctx.memory(|m| m.focused()) == Some(te_id);
                let nav = detect_nav_action(ctx, ed_focused, false);
                egui::CentralPanel::default().show(ctx, |ui| {
                    let view_h = ui.available_height().max(60.0);
                    let mono = FontId::monospace(13.5);
                    let row_h = ui.painter().layout_no_wrap("0".to_string(), mono.clone(), Color32::WHITE).size().y.max(1.0);
                    let mut scroll = egui::ScrollArea::vertical()
                        .id_salt("test-ed-scroll")
                        .max_height(view_h)
                        .auto_shrink([false, false]);
                    if let Some(y) = pending_ed_y.take() {
                        scroll = scroll.scroll_offset(egui::Vec2::new(0.0, y));
                    }
                    let mut te_nav = None;
                    let scroll_out = scroll.show(ui, |ui| {
                        let out = egui::TextEdit::multiline(&mut text)
                            .id(te_id)
                            .font(mono)
                            .desired_width(600.0)
                            .code_editor()
                            .show(ui);
                        if let Some(r) = out.cursor_range {
                            *cursor_char = r.primary.ccursor.index;
                        }
                        te_nav = Some((out.galley.clone(), out.cursor_range, out.state.clone(), out.response.has_focus()));
                    });
                    let cur_y = scroll_out.state.offset.y;
                    let vh = scroll_out.inner_rect.height();
                    let scrollable = (scroll_out.content_size.y - vh).max(0.0);
                    if let Some(act) = nav {
                        if let Some((galley, cr, mut st, has_focus)) = te_nav.take() {
                            if has_focus {
                                let (ny, idx) = compute_editor_nav_target(act, cur_y, scrollable, vh, row_h, &galley, cr, total_chars);
                                st.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(idx))));
                                st.store(ctx, te_id);
                                *cursor_char = idx;
                                *pending_ed_y = Some(ny);
                            }
                        }
                    }
                    *ed_last_y = cur_y;
                    *ed_scrollable_y = scrollable;
                });
            });
        };

        // Focus editor va on dinh layout
        run_step(&ctx, None, true, &mut cursor_char, &mut ed_last_y, &mut ed_scrollable_y, &mut pending_ed_y);
        run_step(&ctx, None, false, &mut cursor_char, &mut ed_last_y, &mut ed_scrollable_y, &mut pending_ed_y);
        assert!(ed_scrollable_y > 800.0, "ed_scrollable_y={ed_scrollable_y}");

        // Shift+PageDown: nhay xuong cuoi file + cuon xuong day
        run_step(&ctx, Some((egui::Key::PageDown, true)), false, &mut cursor_char, &mut ed_last_y, &mut ed_scrollable_y, &mut pending_ed_y);
        assert_eq!(cursor_char, total_chars);
        run_step(&ctx, None, false, &mut cursor_char, &mut ed_last_y, &mut ed_scrollable_y, &mut pending_ed_y);
        assert!((ed_last_y - ed_scrollable_y).abs() < 1.0, "ed_last_y={ed_last_y} max={ed_scrollable_y}");

        // PageUp: lui 1 trang (ca con tro va thanh cuon)
        run_step(&ctx, Some((egui::Key::PageUp, false)), false, &mut cursor_char, &mut ed_last_y, &mut ed_scrollable_y, &mut pending_ed_y);
        assert!(cursor_char < total_chars && cursor_char > 0, "PageUp cursor={cursor_char}");
        run_step(&ctx, None, false, &mut cursor_char, &mut ed_last_y, &mut ed_scrollable_y, &mut pending_ed_y);
        assert!(ed_last_y < ed_scrollable_y - 100.0, "PageUp ed_last_y={ed_last_y}");

        // Shift+PageUp: len dau file
        run_step(&ctx, Some((egui::Key::PageUp, true)), false, &mut cursor_char, &mut ed_last_y, &mut ed_scrollable_y, &mut pending_ed_y);
        assert_eq!(cursor_char, 0);
        run_step(&ctx, None, false, &mut cursor_char, &mut ed_last_y, &mut ed_scrollable_y, &mut pending_ed_y);
        assert_eq!(ed_last_y, 0.0);
    }

    #[test]
    fn session_v080_roundtrip_and_backwards_compat() {
        // 1. Doc file session.json kieu cu v0.7.10 khong co truong moi
        let legacy_json = r#"{"files":["a.md"],"dark":true,"restore":true,"zoom":1.1}"#;
        let parsed: Session = serde_json::from_str(legacy_json).expect("tuong thich nguoc v0.7.10");
        assert_eq!(parsed.files, vec!["a.md".to_string()]);
        assert!(parsed.dark);
        assert_eq!(parsed.reading_font, "sans");
        assert_eq!(parsed.page_width, "comfortable");
        assert_eq!(parsed.math_mode, "mathtype");
        assert!(parsed.show_toc);
        assert!(parsed.ribbon_open);
        assert!(parsed.per_file_state.is_empty());

        // 2. Luu & doc lai day du lich su tab + view type rieng cho tung file
        let mut pfs = HashMap::new();
        pfs.insert(
            norm_path_key(Path::new("C:\\Docs\\BaoCao.md")),
            FileViewState { view: "split".into(), math_mode: "latex".into() },
        );
        pfs.insert(
            norm_path_key(Path::new("C:\\Docs\\GhiChu.md")),
            FileViewState { view: "edit".into(), math_mode: "mathtype".into() },
        );
        let s = Session {
            files: vec!["C:\\Docs\\BaoCao.md".into(), "C:\\Docs\\GhiChu.md".into()],
            active_file: Some("C:\\Docs\\GhiChu.md".into()),
            closed: vec!["C:\\Docs\\Cu.md".into()],
            per_file_state: pfs,
            dark: false,
            theme_mode: "sepia".into(),
            reading_font: "serif".into(),
            page_width: "compact".into(),
            math_mode: "mathtype".into(),
            restore: true,
            zoom: 1.2,
            recent: vec!["C:\\Docs\\BaoCao.md".into()],
            autosave: true,
            accent: 1,
            word_wrap: true,
            sync_scroll: false,
            show_toc: true,
            sidebar_tab: 1,
            ribbon_open: true,
            toc_width: 260.0,
            split_width: 540.0,
            window_size: Some([1440.0, 900.0]),
            window_pos: Some([100.0, 80.0]),
            pinned_files: vec![],
            smart_edit: true,
            docx_opts: docx::DocxOpts::report_vn(),
        };
        let raw = serde_json::to_string(&s).unwrap();
        let back: Session = serde_json::from_str(&raw).unwrap();
        assert_eq!(back.active_file.as_deref(), Some("C:\\Docs\\GhiChu.md"));
        assert_eq!(back.closed, vec!["C:\\Docs\\Cu.md".to_string()]);
        assert_eq!(back.theme_mode, "sepia");
        assert_eq!(back.reading_font, "serif");
        assert_eq!(back.page_width, "compact");
        assert_eq!(back.window_size, Some([1440.0, 900.0]));
        assert_eq!(
            back.per_file_state.get(&norm_path_key(Path::new("C:\\Docs\\BaoCao.md"))),
            Some(&FileViewState { view: "split".into(), math_mode: "latex".into() })
        );
    }

    #[test]
    fn doc_undo_redo_multi_step() {
        let mut d = Doc {
            id: 1,
            path: None,
            text: "A".into(),
            saved_text: "A".into(),
            last_snap_text: "A".into(),
            enc: Enc::Utf8,
            mtime: None,
            ast: vec![],
            toc: vec![],
            ast_hash: 0,
            cursor_char: 0,
            sel_start: 0,
            sel_end: 0,
            undo_stack: vec![],
            redo_stack: vec![],
            last_snap_time: Instant::now(),
            math_overrides: HashSet::new(),
            code_wrap_overrides: HashSet::new(),
            pinned: false,
        };
        d.text = "AB".into();
        d.push_undo();
        d.text = "ABC".into();
        d.push_undo();
        assert!(d.undo());
        assert_eq!(d.text, "AB");
        assert!(d.undo());
        assert_eq!(d.text, "A");
        assert!(!d.undo());
        assert!(d.redo());
        assert_eq!(d.text, "AB");
        assert!(d.redo());
        assert_eq!(d.text, "ABC");
    }

    #[test]
    fn page_width_modes_respect_bounds() {
        let c = compute_preview_layout_mode(1400.0, "compact");
        let m = compute_preview_layout_mode(1400.0, "comfortable");
        let f = compute_preview_layout_mode(1400.0, "full");
        assert!(c.paper_w <= 761.0, "compact={}", c.paper_w);
        assert!(m.paper_w <= 981.0 && m.paper_w > c.paper_w, "comfort={}", m.paper_w);
        assert!(f.paper_w > m.paper_w && f.paper_w > 1200.0, "full={}", f.paper_w);
    }

    #[test]
    fn math_multiline_newline_layout() {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let mut h_one = 0.0_f32;
        let mut h_two = 0.0_f32;
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            let one = math::layout(ctx, "a = 1", true, 18.0, Color32::BLACK);
            let two = math::layout(ctx, "a = 1 \\\\ b = 2", true, 18.0, Color32::BLACK);
            h_one = one.asc + one.desc;
            h_two = two.asc + two.desc;
        });
        assert!(
            h_two > h_one * 1.6,
            "cong thuc 2 dong phai cao hon 1 dong: one={h_one} two={h_two}"
        );
    }
}
