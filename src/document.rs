//! Core document logic for Alt-md (single-file document model for the MCP server).
//!
//! The document is a single Markdown file on disk. All offsets exposed by
//! this module are byte offsets into the file's text content (excluding a
//! UTF-8 BOM, whose presence is tracked separately and restored on save).
//!
//! Safety rules implemented here:
//! - Writes go through a temporary file in the same directory + rename
//!   (atomic replace), never an in-place truncate.
//! - Before every write, the bytes currently on disk are hashed and
//!   compared with the hash taken when the document was loaded / last
//!   saved. A mismatch means someone else changed the file: the write is
//!   refused with a conflict error.
//! - The file's dominant newline style (CRLF or LF) is detected at load
//!   and applied to every inserted/replacement fragment, so edits do not
//!   introduce mixed line endings.

use std::collections::hash_map::DefaultHasher;
use std::hash::Hasher;
use std::path::{Path, PathBuf};

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Newline {
    Lf,
    CrLf,
}

impl Newline {
    fn as_str(self) -> &'static str {
        match self {
            Newline::Lf => "\n",
            Newline::CrLf => "\r\n",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Heading {
    /// Heading level, 1..=6.
    pub level: u8,
    /// Plain text of the heading (inline markup removed).
    pub text: String,
    /// Byte offset of the start of the heading in the document text.
    pub start: usize,
    /// Byte offset of the end of this heading's section: the start of the
    /// next heading of the same or higher level, or end of document.
    pub section_end: usize,
}

fn hash_bytes(bytes: &[u8]) -> u64 {
    let mut h = DefaultHasher::new();
    h.write(bytes);
    h.finish()
}

fn parser_options() -> Options {
    Options::ENABLE_GFM
        | Options::ENABLE_TABLES
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_FOOTNOTES
}

pub struct Document {
    path: PathBuf,
    /// Text content without BOM.
    content: String,
    bom: bool,
    newline: Newline,
    /// Hash of the exact bytes on disk (BOM included) as last seen.
    disk_hash: u64,
}

impl Document {
    pub fn load(path: &Path) -> Result<Self, String> {
        let bytes = std::fs::read(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        let disk_hash = hash_bytes(&bytes);
        let text = String::from_utf8(bytes)
            .map_err(|e| format!("{} is not valid UTF-8: {e}", path.display()))?;
        let (bom, content) = match text.strip_prefix('\u{feff}') {
            Some(rest) => (true, rest.to_string()),
            None => (false, text),
        };
        let crlf = content.matches("\r\n").count();
        let lone_lf = content.matches('\n').count() - crlf;
        let newline = if crlf > 0 && crlf >= lone_lf {
            Newline::CrLf
        } else {
            Newline::Lf
        };
        Ok(Self {
            path: path.to_path_buf(),
            content,
            bom,
            newline,
            disk_hash,
        })
    }

    pub fn content(&self) -> &str {
        &self.content
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn bom(&self) -> bool {
        self.bom
    }

    pub fn newline(&self) -> Newline {
        self.newline
    }

    /// Overwrite the file with the caller's full text (the GUI's save).
    /// Same safety rules as every other write: the external-modification
    /// check runs first, then the atomic temp-file + rename replace,
    /// with BOM and newline style preserved.
    pub fn overwrite(&mut self, new_content: String) -> Result<(), String> {
        self.save(new_content)
    }

    /// Write `content` to a path that this process has not loaded
    /// (the GUI's "save as"), atomically (temp file + rename), and
    /// return a `Document` bound to it for later checked overwrites.
    /// An existing file at `path` is replaced; the native save dialog
    /// has already asked the user about that.
    pub fn write_new(
        path: &Path,
        content: &str,
        bom: bool,
        newline: Newline,
    ) -> Result<Self, String> {
        let mut doc = Self {
            path: path.to_path_buf(),
            content: String::new(),
            bom,
            newline,
            disk_hash: 0,
        };
        let bytes = doc.full_bytes(content);
        let dir = path.parent().unwrap_or_else(|| Path::new("."));
        let file_name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "document.md".to_string());
        let tmp_path = dir.join(format!(".{file_name}.tmp-{}", std::process::id()));
        std::fs::write(&tmp_path, &bytes)
            .map_err(|e| format!("failed to write temp file {}: {e}", tmp_path.display()))?;
        if let Ok(meta) = std::fs::metadata(path) {
            let _ = std::fs::set_permissions(&tmp_path, meta.permissions());
        }
        std::fs::rename(&tmp_path, path).map_err(|e| {
            format!(
                "failed to rename {} over {}: {e}",
                tmp_path.display(),
                path.display()
            )
        })?;
        doc.disk_hash = hash_bytes(&bytes);
        doc.content = content.to_string();
        Ok(doc)
    }

    /// Normalize a caller-supplied fragment to the file's newline style.
    fn normalize_newlines(&self, s: &str) -> String {
        let lf = s.replace("\r\n", "\n");
        match self.newline {
            Newline::Lf => lf,
            Newline::CrLf => lf.replace('\n', "\r\n"),
        }
    }

    fn full_bytes(&self, content: &str) -> Vec<u8> {
        let mut s = String::with_capacity(content.len() + 3);
        if self.bom {
            s.push('\u{feff}');
        }
        s.push_str(content);
        s.into_bytes()
    }

    /// Refuse to write if the file on disk no longer matches what we loaded.
    fn check_disk_unchanged(&self) -> Result<(), String> {
        let bytes = std::fs::read(&self.path)
            .map_err(|e| format!("failed to re-read {}: {e}", self.path.display()))?;
        if hash_bytes(&bytes) != self.disk_hash {
            return Err(
                "conflict: the file was modified externally since it was loaded; \
                 refusing to overwrite"
                    .to_string(),
            );
        }
        Ok(())
    }

    /// Atomically replace the file with `new_content` (temp file + rename),
    /// after the external-modification check.
    fn save(&mut self, new_content: String) -> Result<(), String> {
        self.check_disk_unchanged()?;
        let bytes = self.full_bytes(&new_content);
        let dir = self.path.parent().unwrap_or_else(|| Path::new("."));
        let file_name = self
            .path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "document.md".to_string());
        let tmp_path = dir.join(format!(".{file_name}.tmp-{}", std::process::id()));
        std::fs::write(&tmp_path, &bytes)
            .map_err(|e| format!("failed to write temp file {}: {e}", tmp_path.display()))?;
        // Preserve the original file's permissions across the rename.
        if let Ok(meta) = std::fs::metadata(&self.path) {
            let _ = std::fs::set_permissions(&tmp_path, meta.permissions());
        }
        std::fs::rename(&tmp_path, &self.path).map_err(|e| {
            format!(
                "failed to rename {} over {}: {e}",
                tmp_path.display(),
                self.path.display()
            )
        })?;
        self.disk_hash = hash_bytes(&bytes);
        self.content = new_content;
        Ok(())
    }

    // ---------- read operations ----------

    pub fn get_text(&self, start: Option<usize>, end: Option<usize>) -> Result<String, String> {
        let len = self.content.len();
        let start = start.unwrap_or(0);
        let end = end.unwrap_or(len);
        self.check_range(start, end)?;
        Ok(self.content[start..end].to_string())
    }

    pub fn outline(&self) -> Vec<Heading> {
        let mut raw: Vec<(u8, String, usize)> = Vec::new();
        let mut current: Option<(u8, usize, String)> = None;
        let parser = Parser::new_ext(&self.content, parser_options()).into_offset_iter();
        for (event, range) in parser {
            match event {
                Event::Start(Tag::Heading { level, .. }) => {
                    current = Some((level as u8, range.start, String::new()));
                }
                Event::End(TagEnd::Heading(_)) => {
                    if let Some((level, start, text)) = current.take() {
                        raw.push((level, text.trim().to_string(), start));
                    }
                }
                Event::Text(t) | Event::Code(t) => {
                    if let Some((_, _, buf)) = &mut current {
                        buf.push_str(&t);
                    }
                }
                Event::SoftBreak | Event::HardBreak => {
                    if let Some((_, _, buf)) = &mut current {
                        buf.push(' ');
                    }
                }
                _ => {}
            }
        }
        let mut headings: Vec<Heading> = raw
            .iter()
            .map(|(level, text, start)| Heading {
                level: *level,
                text: text.clone(),
                start: *start,
                section_end: self.content.len(),
            })
            .collect();
        for i in 0..headings.len() {
            for j in (i + 1)..headings.len() {
                if headings[j].level <= headings[i].level {
                    headings[i].section_end = headings[j].start;
                    break;
                }
            }
        }
        headings
    }

    /// Find exactly one heading by its plain text.
    fn find_heading(&self, heading: &str) -> Result<Heading, String> {
        let matches: Vec<Heading> = self
            .outline()
            .into_iter()
            .filter(|h| h.text == heading.trim())
            .collect();
        match matches.len() {
            0 => Err(format!("heading not found: {heading:?}")),
            1 => Ok(matches.into_iter().next().unwrap()),
            n => Err(format!(
                "heading {heading:?} is ambiguous: {n} matches; use replace_range instead"
            )),
        }
    }

    pub fn get_section(&self, heading: &str) -> Result<String, String> {
        let h = self.find_heading(heading)?;
        Ok(self.content[h.start..h.section_end].to_string())
    }

    pub fn render_html(&self) -> String {
        let parser = Parser::new_ext(&self.content, parser_options());
        let mut html = String::new();
        pulldown_cmark::html::push_html(&mut html, parser);
        html
    }

    // ---------- write operations ----------

    fn check_range(&self, start: usize, end: usize) -> Result<(), String> {
        if start > end {
            return Err(format!("invalid range: start {start} > end {end}"));
        }
        if end > self.content.len() {
            return Err(format!(
                "range end {end} is beyond document length {}",
                self.content.len()
            ));
        }
        if !self.content.is_char_boundary(start) || !self.content.is_char_boundary(end) {
            return Err("range boundary is not a UTF-8 character boundary".to_string());
        }
        Ok(())
    }

    pub fn replace_range(
        &mut self,
        start: usize,
        end: usize,
        text: &str,
    ) -> Result<(), String> {
        self.check_range(start, end)?;
        let text = self.normalize_newlines(text);
        let mut new = String::with_capacity(self.content.len() - (end - start) + text.len());
        new.push_str(&self.content[..start]);
        new.push_str(&text);
        new.push_str(&self.content[end..]);
        self.save(new)
    }

    pub fn insert(&mut self, offset: usize, text: &str) -> Result<(), String> {
        self.replace_range(offset, offset, text)
    }

    pub fn replace_section(&mut self, heading: &str, text: &str) -> Result<(), String> {
        let h = self.find_heading(heading)?;
        let mut text = self.normalize_newlines(text);
        // If another section follows, the replacement must end with a
        // newline or the following heading would be glued onto its last line.
        if h.section_end < self.content.len() && !text.ends_with('\n') {
            text.push_str(self.newline.as_str());
        }
        self.replace_range(h.start, h.section_end, &text)
    }

    pub fn search_replace(&mut self, search: &str, replacement: &str) -> Result<(), String> {
        let search = self.normalize_newlines(search);
        if search.is_empty() {
            return Err("search string must not be empty".to_string());
        }
        let count = self.content.matches(&search).count();
        match count {
            0 => Err(format!("search string not found: {search:?}")),
            1 => {
                let replacement = self.normalize_newlines(replacement);
                let new = self.content.replacen(&search, &replacement, 1);
                self.save(new)
            }
            n => Err(format!(
                "search string is ambiguous: {n} matches; refusing to replace"
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    /// Create a fixture file inside the project folder (per task rules,
    /// temp files live in the workspace, not the OS temp dir).
    fn fixture(name: &str, bytes: &[u8]) -> PathBuf {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("test-tmp");
        std::fs::create_dir_all(&dir).unwrap();
        let unique = COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = dir.join(format!("{}-{}-{name}", std::process::id(), unique));
        std::fs::write(&path, bytes).unwrap();
        path
    }

    const SAMPLE: &str = "# Title\n\nIntro paragraph.\n\n## Alpha\n\nAlpha body.\n\n### Alpha Deep\n\nDeep body.\n\n## Beta\n\nBeta body.\n\n# Appendix\n\nLast.\n";

    #[test]
    fn outline_levels_texts_and_offsets() {
        let path = fixture("outline.md", SAMPLE.as_bytes());
        let doc = Document::load(&path).unwrap();
        let outline = doc.outline();
        let texts: Vec<(&str, u8)> = outline.iter().map(|h| (h.text.as_str(), h.level)).collect();
        assert_eq!(
            texts,
            vec![
                ("Title", 1),
                ("Alpha", 2),
                ("Alpha Deep", 3),
                ("Beta", 2),
                ("Appendix", 1)
            ]
        );
        // Every heading start must point at the '#' in the source.
        for h in &outline {
            assert_eq!(&doc.content()[h.start..h.start + 1], "#");
        }
    }

    #[test]
    fn section_extraction_includes_subsections() {
        let path = fixture("section.md", SAMPLE.as_bytes());
        let doc = Document::load(&path).unwrap();
        let alpha = doc.get_section("Alpha").unwrap();
        assert!(alpha.contains("Alpha body."));
        assert!(alpha.contains("### Alpha Deep"));
        assert!(alpha.contains("Deep body."));
        assert!(!alpha.contains("Beta body."));
        let beta = doc.get_section("Beta").unwrap();
        assert!(beta.contains("Beta body."));
        assert!(!beta.contains("Appendix"));
        assert!(doc.get_section("Missing").is_err());
    }

    #[test]
    fn replace_section_only_touches_that_section() {
        let path = fixture("replace-section.md", SAMPLE.as_bytes());
        let mut doc = Document::load(&path).unwrap();
        doc.replace_section("Beta", "## Beta\n\nReplaced.\n").unwrap();
        let after = std::fs::read_to_string(&path).unwrap();
        assert!(after.contains("Replaced."));
        assert!(after.contains("Alpha body."));
        assert!(after.contains("# Appendix"));
        // The heading after the replaced section must still start a line.
        assert!(after.contains("Replaced.\n\n# Appendix") || after.contains("Replaced.\n# Appendix"));
    }

    #[test]
    fn search_replace_unique_duplicate_missing() {
        let path = fixture("search.md", SAMPLE.as_bytes());
        let mut doc = Document::load(&path).unwrap();
        doc.search_replace("Intro paragraph.", "Opening paragraph.")
            .unwrap();
        assert!(doc.content().contains("Opening paragraph."));
        // "body." appears several times -> ambiguous.
        assert!(doc.search_replace("body.", "x").is_err());
        // Missing string -> error.
        assert!(doc.search_replace("no such text", "x").is_err());
        // Failed replaces must not have modified the document.
        assert!(doc.content().contains("Alpha body."));
    }

    #[test]
    fn replace_range_and_insert_validate_boundaries() {
        let path = fixture("range.md", "aébc\n".as_bytes());
        let mut doc = Document::load(&path).unwrap();
        doc.insert(0, ">> ").unwrap();
        assert!(doc.content().starts_with(">> a"));
        // 'é' starts at byte 4 and spans 2 bytes, so byte 5 is inside it:
        let inside = doc.content().char_indices().nth(4).map(|(i, _)| i).unwrap() + 1;
        assert!(doc.replace_range(inside, inside, "x").is_err());
        assert!(doc.replace_range(0, usize::MAX, "x").is_err());
        assert!(doc.replace_range(5, 4, "x").is_err());
    }

    #[test]
    fn conflict_detected_and_write_refused() {
        let path = fixture("conflict.md", SAMPLE.as_bytes());
        let mut doc = Document::load(&path).unwrap();
        // Someone else rewrites the file behind our back.
        std::fs::write(&path, "# Hijacked\n").unwrap();
        let err = doc.search_replace("Intro paragraph.", "x").unwrap_err();
        assert!(err.contains("conflict"), "unexpected error: {err}");
        // The external version must be untouched by the refused write.
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "# Hijacked\n");
    }

    #[test]
    fn crlf_and_bom_preserved() {
        let original = "\u{feff}# 見出し\r\n\r\n本文です。\r\n\r\n## 節\r\n\r\n中身。\r\n";
        let path = fixture("crlf.md", original.as_bytes());
        let mut doc = Document::load(&path).unwrap();
        assert_eq!(doc.newline(), Newline::CrLf);
        // Caller passes LF-only fragments; the file must stay pure CRLF.
        doc.search_replace("中身。", "差し替え。\n次の行。").unwrap();
        let raw = std::fs::read(&path).unwrap();
        assert_eq!(&raw[..3], b"\xef\xbb\xbf", "BOM must be preserved");
        let text = String::from_utf8(raw).unwrap();
        let body = text.strip_prefix('\u{feff}').unwrap();
        // No lone LF anywhere.
        let stripped = body.replace("\r\n", "");
        assert!(!stripped.contains('\n'), "lone LF found in: {body:?}");
        assert!(body.contains("差し替え。\r\n次の行。"));
    }

    #[test]
    fn render_html_renders_headings_and_table() {
        let md = "# Hi\n\n| a | b |\n|---|---|\n| 1 | 2 |\n";
        let path = fixture("html.md", md.as_bytes());
        let doc = Document::load(&path).unwrap();
        let html = doc.render_html();
        assert!(html.contains("<h1>Hi</h1>"), "html: {html}");
        assert!(html.contains("<table>"), "html: {html}");
    }

    #[test]
    fn overwrite_and_write_new_roundtrip() {
        // overwrite(): full-text save through the checked path.
        let path = fixture("overwrite.md", SAMPLE.as_bytes());
        let mut doc = Document::load(&path).unwrap();
        doc.overwrite("# Replaced\n\nNew body.\n".to_string()).unwrap();
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "# Replaced\n\nNew body.\n"
        );
        // A second overwrite must succeed (the hash moved with the save).
        doc.overwrite("# Again\n".to_string()).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "# Again\n");

        // write_new(): creates a file and returns a bound document whose
        // later overwrite() passes the conflict check.
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("test-tmp");
        let new_path = dir.join(format!("{}-write-new.md", std::process::id()));
        let _ = std::fs::remove_file(&new_path);
        let mut doc2 =
            Document::write_new(&new_path, "# Fresh\r\n\r\nBody.\r\n", true, Newline::CrLf)
                .unwrap();
        let raw = std::fs::read(&new_path).unwrap();
        assert_eq!(&raw[..3], b"\xef\xbb\xbf", "BOM must be written");
        doc2.overwrite("# Fresh\r\n\r\nEdited.\r\n".to_string())
            .unwrap();
        assert!(std::fs::read_to_string(&new_path)
            .unwrap()
            .contains("Edited."));
        let _ = std::fs::remove_file(&new_path);
    }

    #[test]
    fn atomic_save_leaves_no_temp_file() {
        let path = fixture("atomic.md", SAMPLE.as_bytes());
        let mut doc = Document::load(&path).unwrap();
        doc.insert(0, "").unwrap();
        let dir = path.parent().unwrap();
        let own_tmp_prefix = format!(".{}.tmp-", path.file_name().unwrap().to_string_lossy());
        let leftovers: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.starts_with(&own_tmp_prefix))
            .collect();
        assert!(leftovers.is_empty(), "temp files left behind: {leftovers:?}");
    }
}
