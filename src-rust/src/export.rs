//! Xuat PDF sach (qua Edge/Chrome headless, khong dinh file:///) va xuat hang loat (v1.0.0).

use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static JOB_SEQ: AtomicU64 = AtomicU64::new(1);

/// Tim danh sach trinh duyet Chromium co san tren Windows de xuat PDF sach.
/// Uu tien Chrome (chay dong bo, khong de lai thu muc profile tam), du phong Edge.
pub fn find_browsers_for_pdf() -> Vec<PathBuf> {
    let mut candidates = vec![
        PathBuf::from(r"C:\Program Files\Google\Chrome\Application\chrome.exe"),
        PathBuf::from(r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe"),
    ];
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        candidates.push(PathBuf::from(local).join(r"Google\Chrome\Application\chrome.exe"));
    }
    candidates.push(PathBuf::from(r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"));
    candidates.push(PathBuf::from(r"C:\Program Files\Microsoft\Edge\Application\msedge.exe"));
    candidates.into_iter().filter(|p| p.exists()).collect()
}

/// Tim Microsoft Edge hoac Google Chrome co san tren Windows de xuat PDF sach.
pub fn find_browser_for_pdf() -> Option<PathBuf> {
    find_browsers_for_pdf().into_iter().next()
}

fn is_complete_pdf_bytes(head: &[u8], tail: &[u8], total_len: u64) -> bool {
    total_len >= 100 && head.starts_with(b"%PDF-") && tail.windows(5).any(|w| w == b"%%EOF")
}

fn check_complete_pdf_file(path: &Path) -> Option<u64> {
    let mut f = std::fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    if len < 100 {
        return None;
    }
    let mut head = [0u8; 8];
    f.read_exact(&mut head).ok()?;
    let tail_len = len.min(128) as usize;
    f.seek(SeekFrom::End(-(tail_len as i64))).ok()?;
    let mut tail = vec![0u8; tail_len];
    f.read_exact(&mut tail).ok()?;
    is_complete_pdf_bytes(&head, &tail, len).then_some(len)
}

/// Don cac thu muc profile/tep tam cu hon 5 phut (Edge co the giu khoa vai giay sau khi in).
fn cleanup_stale_jobs(tmp_dir: &Path) {
    let Ok(rd) = std::fs::read_dir(tmp_dir) else { return };
    let now = SystemTime::now();
    for entry in rd.flatten() {
        let p = entry.path();
        let old = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| now.duration_since(t).ok())
            .is_some_and(|age| age > Duration::from_secs(300));
        if old {
            if p.is_dir() {
                let _ = std::fs::remove_dir_all(&p);
            } else {
                let _ = std::fs::remove_file(&p);
            }
        }
    }
}

/// Xuat PDF sach bang mot trinh duyet Chromium cu the.
/// Khi ung dung duoc mo tu Explorer, Edge co the tra ma 0 sau ~20-35ms trong khi
/// tien trinh con tiep tuc tao PDF, vi vay khong xoa HTML tam ngay sau `cmd.status()`
/// ma cho den khi tep PDF tam hoan tat (`%PDF-...%%EOF`) va kich thuoc on dinh.
pub fn export_clean_pdf_with_browser(browser: &Path, html: &str, out_pdf: &Path) -> Result<(), String> {
    let tmp_dir = std::env::temp_dir().join("MarkdownTabs").join("pdf_job");
    std::fs::create_dir_all(&tmp_dir).map_err(|e| format!("Không tạo được thư mục tạm: {e}"))?;
    cleanup_stale_jobs(&tmp_dir);

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let seq = JOB_SEQ.fetch_add(1, Ordering::Relaxed);
    let job_id = format!("{stamp}_{seq}");
    let tmp_html = tmp_dir.join(format!("job_{job_id}.html"));
    let tmp_pdf = tmp_dir.join(format!("out_{job_id}.pdf"));
    let profile_dir = tmp_dir.join(format!("prof_{job_id}"));

    std::fs::write(&tmp_html, html).map_err(|e| format!("Không ghi được HTML tạm: {e}"))?;
    let url = format!(
        "file:///{}",
        crate::docx::encode_uri(&tmp_html.to_string_lossy().replace('\\', "/").trim_start_matches('/'))
    );
    let mut cmd = Command::new(browser);
    cmd.args([
        "--headless=new",
        "--disable-gpu",
        "--no-first-run",
        "--disable-extensions",
        &format!("--user-data-dir={}", profile_dir.display()),
        &format!("--print-to-pdf={}", tmp_pdf.display()),
        "--no-pdf-header-footer",
        &url,
    ])
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }

    let status = match cmd.status() {
        Ok(s) => s,
        Err(e) => {
            let _ = std::fs::remove_file(&tmp_html);
            let _ = std::fs::remove_file(&tmp_pdf);
            let _ = std::fs::remove_dir_all(&profile_dir);
            return Err(format!("Lỗi chạy trình duyệt xuất PDF: {e}"));
        }
    };
    if !status.success() {
        let _ = std::fs::remove_file(&tmp_html);
        let _ = std::fs::remove_file(&tmp_pdf);
        let _ = std::fs::remove_dir_all(&profile_dir);
        return Err(format!("Trình duyệt trả mã lỗi: {status}"));
    }

    let deadline = Instant::now() + Duration::from_secs(60);
    let mut last_size: Option<u64> = None;
    let mut ready = false;
    while Instant::now() < deadline {
        if let Some(sz) = check_complete_pdf_file(&tmp_pdf) {
            if last_size == Some(sz) {
                ready = true;
                break;
            }
            last_size = Some(sz);
        } else {
            last_size = None;
        }
        std::thread::sleep(Duration::from_millis(80));
    }

    let _ = std::fs::remove_file(&tmp_html);
    let _ = std::fs::remove_dir_all(&profile_dir);

    if !ready {
        let _ = std::fs::remove_file(&tmp_pdf);
        return Err("Không tạo được tệp PDF đầu ra.".into());
    }
    if let Some(parent) = out_pdf.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| format!("Không tạo được thư mục đích: {e}"))?;
        }
    }
    let copy_res = std::fs::copy(&tmp_pdf, out_pdf);
    let _ = std::fs::remove_file(&tmp_pdf);
    copy_res.map_err(|e| format!("Không ghi được tệp PDF đầu ra: {e}"))?;
    Ok(())
}

/// Xuat PDF sach tu noi dung HTML bang Chrome/Edge headless (`--no-pdf-header-footer`).
pub fn export_clean_pdf(html: &str, out_pdf: &Path) -> Result<(), String> {
    let browsers = find_browsers_for_pdf();
    if browsers.is_empty() {
        return Err("Không tìm thấy Microsoft Edge hoặc Google Chrome trên máy.".to_string());
    }
    let mut last_err = String::new();
    for browser in browsers {
        match export_clean_pdf_with_browser(&browser, html, out_pdf) {
            Ok(()) => return Ok(()),
            Err(e) => last_err = e,
        }
    }
    Err(last_err)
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

    #[test]
    fn is_complete_pdf_validates_header_and_eof() {
        assert!(!is_complete_pdf_bytes(b"NOTPDF", b"%%EOF\n", 500));
        assert!(!is_complete_pdf_bytes(b"%PDF-1.7", b"truncated", 500));
        assert!(!is_complete_pdf_bytes(b"%PDF-1.7", b"%%EOF\n", 50));
        assert!(is_complete_pdf_bytes(b"%PDF-1.7", b"startxref\n123\n%%EOF\r\n", 500));
    }

    #[test]
    fn all_installed_browsers_export_valid_pdf_and_overwrite_existing() {
        let browsers = find_browsers_for_pdf();
        if browsers.is_empty() {
            return;
        }
        let html = crate::features::html_from_markdown_rich(
            "# Bao cao PDF\n\nNoi dung tieng Viet co dau va cong thuc $x^2 + y^2$.\n",
            "PDF Multi",
            false,
            Path::new("."),
            "light",
            false,
        );
        let dir = std::env::temp_dir().join("mdt_pdf_unicode_test");
        let _ = std::fs::create_dir_all(&dir);
        for (i, browser) in browsers.iter().enumerate() {
            let out = dir.join(format!("báo cáo thử nghiệm {i}.pdf"));
            // Ghi san noi dung cu gia de dam bao code khong bao thanh cong nham tren tep cu
            std::fs::write(&out, b"STALE").unwrap();
            export_clean_pdf_with_browser(browser, &html, &out)
                .unwrap_or_else(|e| panic!("browser {} that bai: {e}", browser.display()));
            let bytes = std::fs::read(&out).unwrap();
            assert!(bytes.starts_with(b"%PDF-"), "khong phai PDF tu {}", browser.display());
            assert!(bytes.len() > 2000, "pdf qua nho tu {}", browser.display());
            let _ = std::fs::remove_file(&out);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
