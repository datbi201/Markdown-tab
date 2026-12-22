//! Xuat PDF sach (qua Edge/Chrome headless, khong dinh file:///) va xuat hang loat (v1.0.0).

use std::path::{Path, PathBuf};

/// Tim Microsoft Edge hoac Google Chrome co san tren Windows de xuat PDF sach.
pub fn find_browser_for_pdf() -> Option<PathBuf> {
    let candidates = [
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
    ];
    for c in candidates {
        let p = PathBuf::from(c);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

/// Xuat PDF sach tu noi dung HTML bang Edge/Chrome headless (`--no-pdf-header-footer`).
pub fn export_clean_pdf(html: &str, out_pdf: &Path) -> Result<(), String> {
    let browser = find_browser_for_pdf()
        .ok_or_else(|| "Không tìm thấy Microsoft Edge hoặc Google Chrome trên máy.".to_string())?;
    let tmp_dir = std::env::temp_dir().join("MarkdownTabs").join("pdf_job");
    std::fs::create_dir_all(&tmp_dir).map_err(|e| format!("Không tạo được thư mục tạm: {e}"))?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let tmp_html = tmp_dir.join(format!("job_{stamp}.html"));
    let profile_dir = tmp_dir.join(format!("prof_{stamp}"));
    std::fs::write(&tmp_html, html).map_err(|e| format!("Không ghi được HTML tạm: {e}"))?;
    if let Some(parent) = out_pdf.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let url = format!(
        "file:///{}",
        crate::docx::encode_uri(&tmp_html.to_string_lossy().replace('\\', "/").trim_start_matches('/'))
    );
    let mut cmd = std::process::Command::new(&browser);
    cmd.args([
        "--headless=new",
        "--disable-gpu",
        "--no-first-run",
        &format!("--user-data-dir={}", profile_dir.display()),
        &format!("--print-to-pdf={}", out_pdf.display()),
        "--no-pdf-header-footer",
        &url,
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let status = cmd.status().map_err(|e| format!("Lỗi chạy trình duyệt xuất PDF: {e}"))?;
    let _ = std::fs::remove_file(&tmp_html);
    let _ = std::fs::remove_dir_all(&profile_dir);
    if !status.success() {
        return Err(format!("Trình duyệt trả mã lỗi: {status}"));
    }
    if !out_pdf.exists() {
        return Err("Không tạo được tệp PDF đầu ra.".into());
    }
    let bytes = std::fs::read(out_pdf).map_err(|e| format!("Không đọc kiểm tra được PDF: {e}"))?;
    if bytes.len() < 100 || !bytes.starts_with(b"%PDF-") {
        return Err("Tệp PDF xuất ra không hợp lệ.".into());
    }
    Ok(())
}

#[derive(Clone, Debug)]
pub struct BatchConfig {
    pub from_folder: bool,
    pub include_subfolders: bool,
    pub out_docx: bool,
    pub out_html: bool,
    pub out_pdf: bool,
    pub out_dir: PathBuf,
}

impl Default for BatchConfig {
    fn default() -> Self {
        Self {
            from_folder: false,
            include_subfolders: true,
            out_docx: true,
            out_html: true,
            out_pdf: false,
            out_dir: std::env::temp_dir().join("MarkdownTabs").join("exports"),
        }
    }
}

pub fn collect_folder_md(dir: &Path, recursive: bool, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            if recursive {
                let name = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                if !matches!(name.as_str(), ".git" | "target" | "node_modules") && !name.starts_with('.') {
                    collect_folder_md(&p, true, out);
                }
            }
        } else if crate::is_md_path(&p) {
            out.push(p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headless_pdf_creates_valid_pdf_when_browser_exists() {
        if find_browser_for_pdf().is_none() {
            return;
        }
        let html = crate::features::html_from_markdown_rich(
            "# Bao cao PDF\n\nChi phi $0,777/m.\n\n> [!NOTE]\n> Kiem thu xuat PDF sach.\n\n$$E = mc^2$$\n",
            "PDF Test",
            false,
            Path::new("."),
            "light",
            true,
        );
        let out = std::env::var("MDT_PDF_OUT")
            .map(PathBuf::from)
            .unwrap_or_else(|_| std::env::temp_dir().join("mdt-test-v100.pdf"));
        export_clean_pdf(&html, &out).expect("phai xuat duoc PDF sach");
        let head = std::fs::read(&out).unwrap();
        assert!(head.starts_with(b"%PDF-"));
        assert!(head.len() > 2000, "pdf qua nho: {}", head.len());
    }
}
