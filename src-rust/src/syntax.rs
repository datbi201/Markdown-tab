//! Bo to mau cu phap nhe noi bo (khong phu thuoc crate ngoai).
//! Ho tro: Python, Bash/PowerShell, SQL, JSON, YAML, Rust, HTML/CSS, LaTeX.

use eframe::egui::{self, text::LayoutJob, Color32, FontId, TextFormat};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Python,
    Shell,
    Sql,
    Json,
    Yaml,
    Rust,
    Web,
    Latex,
    Plain,
}

impl Lang {
    pub fn from_info(info: &str) -> Self {
        let k = info.split_whitespace().next().unwrap_or("").trim().to_ascii_lowercase();
        match k.as_str() {
            "py" | "python" | "python3" => Lang::Python,
            "sh" | "bash" | "zsh" | "shell" | "ps1" | "powershell" | "pwsh" | "cmd" | "bat" => Lang::Shell,
            "sql" | "postgres" | "postgresql" | "sqlite" | "mysql" | "tsql" => Lang::Sql,
            "json" | "jsonc" => Lang::Json,
            "yaml" | "yml" | "toml" => Lang::Yaml,
            "rs" | "rust" => Lang::Rust,
            "html" | "xml" | "svg" | "css" | "js" | "javascript" | "ts" | "typescript" => Lang::Web,
            "tex" | "latex" | "math" => Lang::Latex,
            _ => Lang::Plain,
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum TokKind {
    Plain,
    Keyword,
    StringLit,
    Number,
    Comment,
    TypeOrFn,
    Accent,
}

struct Palette {
    plain: Color32,
    kw: Color32,
    str_c: Color32,
    num: Color32,
    cmt: Color32,
    ty: Color32,
    acc: Color32,
}

fn palette(dark: bool, sepia: bool) -> Palette {
    if dark {
        Palette {
            plain: Color32::from_rgb(230, 237, 243),
            kw: Color32::from_rgb(255, 123, 114),
            str_c: Color32::from_rgb(165, 214, 255),
            num: Color32::from_rgb(121, 192, 255),
            cmt: Color32::from_rgb(139, 148, 158),
            ty: Color32::from_rgb(210, 168, 255),
            acc: Color32::from_rgb(255, 166, 87),
        }
    } else if sepia {
        Palette {
            plain: Color32::from_rgb(59, 46, 30),
            kw: Color32::from_rgb(160, 42, 32),
            str_c: Color32::from_rgb(26, 92, 112),
            num: Color32::from_rgb(12, 86, 150),
            cmt: Color32::from_rgb(122, 102, 77),
            ty: Color32::from_rgb(108, 48, 146),
            acc: Color32::from_rgb(156, 78, 10),
        }
    } else {
        Palette {
            plain: Color32::from_rgb(15, 23, 42),
            kw: Color32::from_rgb(207, 34, 46),
            str_c: Color32::from_rgb(10, 48, 105),
            num: Color32::from_rgb(5, 80, 174),
            cmt: Color32::from_rgb(110, 119, 129),
            ty: Color32::from_rgb(130, 80, 223),
            acc: Color32::from_rgb(149, 56, 0),
        }
    }
}

fn is_keyword(lang: Lang, w: &str) -> bool {
    match lang {
        Lang::Python => matches!(
            w,
            "def" | "class" | "return" | "if" | "elif" | "else" | "for" | "while" | "in" | "not"
                | "and" | "or" | "import" | "from" | "as" | "with" | "try" | "except" | "finally"
                | "raise" | "pass" | "break" | "continue" | "lambda" | "yield" | "True" | "False"
                | "None" | "async" | "await" | "assert" | "global" | "nonlocal"
        ),
        Lang::Shell => matches!(
            w,
            "if" | "then" | "else" | "elif" | "fi" | "for" | "foreach" | "in" | "do" | "done"
                | "while" | "case" | "esac" | "function" | "return" | "exit" | "export" | "local"
                | "param" | "try" | "catch" | "finally" | "true" | "false" | "echo" | "cd"
                | "Write-Output" | "Get-ChildItem" | "Select-String" | "Copy-Item" | "New-Item"
        ),
        Lang::Sql => {
            let u = w.to_ascii_uppercase();
            matches!(
                u.as_str(),
                "SELECT" | "FROM" | "WHERE" | "JOIN" | "LEFT" | "RIGHT" | "INNER" | "OUTER" | "ON"
                    | "GROUP" | "BY" | "ORDER" | "ASC" | "DESC" | "LIMIT" | "OFFSET" | "INSERT"
                    | "INTO" | "VALUES" | "UPDATE" | "SET" | "DELETE" | "CREATE" | "TABLE" | "DROP"
                    | "ALTER" | "AS" | "AND" | "OR" | "NOT" | "NULL" | "IS" | "IN" | "LIKE"
                    | "HAVING" | "UNION" | "DISTINCT" | "CASE" | "WHEN" | "THEN" | "ELSE" | "END"
                    | "COUNT" | "SUM" | "AVG" | "MIN" | "MAX"
            )
        }
        Lang::Json => matches!(w, "true" | "false" | "null"),
        Lang::Yaml => matches!(w, "true" | "false" | "null" | "yes" | "no" | "True" | "False" | "None"),
        Lang::Rust => matches!(
            w,
            "fn" | "let" | "mut" | "pub" | "struct" | "enum" | "impl" | "trait" | "use" | "mod"
                | "if" | "else" | "match" | "for" | "while" | "loop" | "in" | "return" | "break"
                | "continue" | "where" | "const" | "static" | "type" | "as" | "ref" | "move"
                | "async" | "await" | "self" | "Self" | "super" | "crate" | "true" | "false"
        ),
        Lang::Web => matches!(
            w,
            "function" | "const" | "let" | "var" | "return" | "if" | "else" | "for" | "while"
                | "class" | "import" | "export" | "from" | "async" | "await" | "true" | "false"
                | "null" | "undefined" | "new" | "this"
        ),
        Lang::Latex | Lang::Plain => false,
    }
}

fn is_type_word(lang: Lang, w: &str) -> bool {
    match lang {
        Lang::Python => matches!(w, "int" | "float" | "str" | "bool" | "list" | "dict" | "tuple" | "set" | "object"),
        Lang::Rust => matches!(
            w,
            "String" | "Vec" | "Option" | "Result" | "Some" | "None" | "Ok" | "Err" | "usize"
                | "isize" | "u8" | "u16" | "u32" | "u64" | "i32" | "i64" | "f32" | "f64" | "bool" | "char"
        ),
        _ => false,
    }
}

fn tokenize_line(line: &str, lang: Lang) -> Vec<(TokKind, &str)> {
    if lang == Lang::Plain {
        return vec![(TokKind::Plain, line)];
    }
    let bytes = line.as_bytes();
    let n = bytes.len();
    let mut out = Vec::new();
    let mut i = 0usize;

    let trim = line.trim_start();
    if lang == Lang::Yaml {
        if trim.starts_with('#') {
            return vec![(TokKind::Comment, line)];
        }
        if let Some(colon) = line.find(':') {
            let key = &line[..colon];
            if !key.trim().is_empty() && !key.contains('"') && !key.contains('\'') && (colon + 1 == n || bytes[colon + 1] == b' ' || bytes[colon + 1] == b'\t') {
                out.push((TokKind::TypeOrFn, key));
                out.push((TokKind::Accent, ":"));
                if colon + 1 < n {
                    out.extend(tokenize_line(&line[colon + 1..], Lang::Json));
                }
                return out;
            }
        }
    }

    while i < n {
        let b = bytes[i];
        // Comment
        if (matches!(lang, Lang::Python | Lang::Shell | Lang::Yaml) && b == b'#')
            || (lang == Lang::Latex && b == b'%')
        {
            out.push((TokKind::Comment, &line[i..]));
            break;
        }
        if matches!(lang, Lang::Sql) && b == b'-' && i + 1 < n && bytes[i + 1] == b'-' {
            out.push((TokKind::Comment, &line[i..]));
            break;
        }
        if matches!(lang, Lang::Rust | Lang::Web | Lang::Json) && b == b'/' && i + 1 < n && bytes[i + 1] == b'/' {
            out.push((TokKind::Comment, &line[i..]));
            break;
        }
        // LaTeX command
        if lang == Lang::Latex && b == b'\\' {
            let s = i;
            i += 1;
            while i < n && bytes[i].is_ascii_alphabetic() {
                i += 1;
            }
            out.push((TokKind::Keyword, &line[s..i]));
            continue;
        }
        // HTML tag start
        if lang == Lang::Web && b == b'<' {
            let s = i;
            i += 1;
            if i < n && bytes[i] == b'/' {
                i += 1;
            }
            while i < n && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'-' || bytes[i] == b'_') {
                i += 1;
            }
            if i > s + 1 {
                out.push((TokKind::Keyword, &line[s..i]));
                continue;
            }
            out.push((TokKind::Plain, &line[s..i]));
            continue;
        }
        // String literal
        if b == b'"' || b == b'\'' {
            let q = b;
            let s = i;
            i += 1;
            while i < n {
                if bytes[i] == b'\\' && i + 1 < n {
                    i += 2;
                    continue;
                }
                if bytes[i] == q {
                    i += 1;
                    break;
                }
                i += 1;
            }
            let kind = if lang == Lang::Json && line[i..].trim_start().starts_with(':') {
                TokKind::TypeOrFn
            } else {
                TokKind::StringLit
            };
            out.push((kind, &line[s..i]));
            continue;
        }
        // Shell variable ($foo)
        if lang == Lang::Shell && b == b'$' && i + 1 < n && (bytes[i + 1].is_ascii_alphanumeric() || bytes[i + 1] == b'_' || bytes[i + 1] == b'{') {
            let s = i;
            i += 1;
            while i < n && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b':' || bytes[i] == b'{') {
                i += 1;
            }
            out.push((TokKind::Accent, &line[s..i]));
            continue;
        }
        // Number
        if b.is_ascii_digit() {
            let s = i;
            while i < n && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'.' || bytes[i] == b'_') {
                i += 1;
            }
            out.push((TokKind::Number, &line[s..i]));
            continue;
        }
        // Identifier / keyword
        if b.is_ascii_alphabetic() || b == b'_' {
            let s = i;
            while i < n && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || (lang == Lang::Shell && bytes[i] == b'-')) {
                i += 1;
            }
            let word = &line[s..i];
            let kind = if is_keyword(lang, word) {
                TokKind::Keyword
            } else if is_type_word(lang, word) || (lang == Lang::Python && bytes.get(i) == Some(&b'(')) || (lang == Lang::Rust && bytes.get(i) == Some(&b'(')) {
                TokKind::TypeOrFn
            } else {
                TokKind::Plain
            };
            out.push((kind, word));
            continue;
        }
        // UTF-8 safe single char fallback
        let s = i;
        let ch = line[i..].chars().next().unwrap();
        i += ch.len_utf8();
        out.push((TokKind::Plain, &line[s..i]));
    }
    out
}

pub fn highlight_to_job(code: &str, info: &str, font_size: f32, dark: bool, sepia: bool) -> LayoutJob {
    let lang = Lang::from_info(info);
    let pal = palette(dark, sepia);
    let font = FontId::monospace(font_size);
    let mut job = LayoutJob::default();
    for line in code.split_inclusive('\n') {
        for (kind, seg) in tokenize_line(line, lang) {
            let color = match kind {
                TokKind::Plain => pal.plain,
                TokKind::Keyword => pal.kw,
                TokKind::StringLit => pal.str_c,
                TokKind::Number => pal.num,
                TokKind::Comment => pal.cmt,
                TokKind::TypeOrFn => pal.ty,
                TokKind::Accent => pal.acc,
            };
            job.append(
                seg,
                0.0,
                TextFormat {
                    font_id: font.clone(),
                    color,
                    italics: matches!(kind, TokKind::Comment),
                    ..Default::default()
                },
            );
        }
    }
    if code.is_empty() {
        job.append("", 0.0, TextFormat { font_id: font, color: pal.plain, ..Default::default() });
    }
    job.wrap.break_anywhere = false;
    job
}

pub fn highlight_to_html(code: &str, info: &str) -> String {
    let lang = Lang::from_info(info);
    if lang == Lang::Plain {
        return crate::docx::xml_escape(code);
    }
    let mut out = String::with_capacity(code.len() + 64);
    for line in code.split_inclusive('\n') {
        for (kind, seg) in tokenize_line(line, lang) {
            let esc = crate::docx::xml_escape(seg);
            match kind {
                TokKind::Plain => out.push_str(&esc),
                TokKind::Keyword => out.push_str(&format!("<span class=\"tok-kw\">{esc}</span>")),
                TokKind::StringLit => out.push_str(&format!("<span class=\"tok-str\">{esc}</span>")),
                TokKind::Number => out.push_str(&format!("<span class=\"tok-num\">{esc}</span>")),
                TokKind::Comment => out.push_str(&format!("<span class=\"tok-cmt\">{esc}</span>")),
                TokKind::TypeOrFn => out.push_str(&format!("<span class=\"tok-ty\">{esc}</span>")),
                TokKind::Accent => out.push_str(&format!("<span class=\"tok-acc\">{esc}</span>")),
            }
        }
    }
    out
}

pub fn ensure_plain_font_note() -> egui::Color32 {
    Color32::TRANSPARENT
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlights_python_sql_rust() {
        let py = "def calc(x): # note\n    return x * 2.5\n";
        let html = highlight_to_html(py, "python");
        assert!(html.contains("tok-kw\">def"), "{html}");
        assert!(html.contains("tok-ty\">calc"), "{html}");
        assert!(html.contains("tok-cmt\"># note"), "{html}");
        assert!(html.contains("tok-num\">2.5"), "{html}");

        let sql = "SELECT * FROM pipes WHERE t < 8.0 -- kiem tra\n";
        let sh = highlight_to_html(sql, "sql");
        assert!(sh.contains("tok-kw\">SELECT"), "{sh}");
        assert!(sh.contains("tok-cmt\">-- kiem tra"), "{sh}");
    }

    #[test]
    fn handles_utf8_vietnamese_in_code() {
        let s = "# Kiểm tra độ dày ăn mòn\nlet ten = \"Đường ống\";\n";
        let html = highlight_to_html(s, "python");
        assert!(html.contains("Kiểm tra độ dày ăn mòn"), "{html}");
        assert!(html.contains("Đường ống"), "{html}");
    }
}
