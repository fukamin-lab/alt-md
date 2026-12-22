//! Minimal eframe GUI for Alt-md (integrated from the GUI spike).
//!
//! What it proves (compile + headless smoke level):
//! * blocks from `alt_md::block_index` are rendered as labels,
//! * clicking a block swaps *only that block* into a standard egui
//!   `TextEdit` holding the block's Markdown source; losing focus writes
//!   the buffer back through `replace_block` (all other bytes untouched),
//! * a full-source mode (one `TextEdit` for the whole document) exists as
//!   the fallback editing surface,
//! * documents live in tabs; dropping files onto the window opens each
//!   one as a new tab (an already-open file is focused, not duplicated),
//! * a Notepad-style File menu offers Open (native dialog), Overwrite
//!   save (Ctrl+S) and Save As (Ctrl+Shift+S), reusing the checked,
//!   atomic save path from `alt_md::document`,
//! * a Japanese system font is loaded at startup (egui ships no CJK font).
//!
//! Headless check without a display:
//!   alt-md --blocks [file.md]   # print the block index + round-trip check
//!
//! Real interactive verification (IME, click feel, layout) is a
//! Windows-desktop task and intentionally not claimed here.

use eframe::egui;
use crate::block_index::{parse_blocks, replace_block, Block, BlockKind};
use crate::document::{Document, Newline};
use pulldown_cmark::{Event, Parser};
use std::path::{Path, PathBuf};

pub fn run(args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
    let file_arg = args.iter().find(|a| !a.starts_with("--")).cloned();
    let first_tab = match &file_arg {
        Some(path) => load_tab(Path::new(path)),
        None => DocTab::detached(None, crate::SAMPLE_MD.to_string()),
    };

    if args.iter().any(|a| a == "--blocks") {
        let initial = &first_tab.source;
        let blocks = parse_blocks(initial);
        println!("{} blocks", blocks.len());
        for (i, b) in blocks.iter().enumerate() {
            println!("[{i}] {:?} range={:?} span={:?}", b.kind, b.range, b.span);
            println!("    {:?}", b.text(initial));
        }
        let rebuilt = crate::block_index::reconstruct(initial, &blocks);
        println!("roundtrip identical: {}", rebuilt == *initial);
        return Ok(());
    }

    // Renderer is pinned to glow/OpenGL. eframe 0.38 defaults to wgpu
    // (DirectX on Windows), and on the target machine the wgpu
    // presentation path flickered visibly whenever the mouse moved over
    // the window, even though the rendered frames themselves were
    // provably stable (frame-by-frame capture diff was ~0). The glow
    // path was verified flicker-free on the real machine on 2026-12-22.
    // Window icon, set explicitly at runtime. The same artwork is embedded
    // in the exe as a Win32 resource (build.rs), which covers Explorer and
    // shortcuts, but the title-bar icon comes from the window icon, so set
    // it here too and keep all three surfaces in sync. The pixel data is a
    // raw 256x256 RGBA dump of assets/icon.png (assets/icon-256.rgba),
    // committed so no image-decoder dependency is needed at runtime.
    const ICON_RGBA: &[u8] = include_bytes!("../assets/icon-256.rgba");
    assert_eq!(ICON_RGBA.len(), 256 * 256 * 4);
    let icon = egui::IconData {
        rgba: ICON_RGBA.to_vec(),
        width: 256,
        height: 256,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([920.0, 720.0])
            .with_title("Alt-md")
            .with_icon(icon),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "Alt-md",
        options,
        Box::new(|cc| Ok(Box::new(SpikeApp::new(cc, first_tab)))),
    )?;
    Ok(())
}

/// Load a file into a tab. On success the tab is bound to a
/// `document::Document` (which carries the save state: disk hash, BOM,
/// newline style). On failure the tab shows the error as its content
/// and stays detached (saving it goes through Save As).
fn load_tab(path: &Path) -> DocTab {
    match Document::load(path) {
        Ok(doc) => DocTab::from_document(doc),
        Err(e) => DocTab::detached(
            Some(path.to_path_buf()),
            format!("# 読み込み失敗\n\n{e}\n"),
        ),
    }
}

/// One open document and its per-document editing state.
struct DocTab {
    path: Option<PathBuf>,
    title: String,
    source: String,
    blocks: Vec<Block>,
    editing: Option<usize>,
    edit_buf: String,
    source_mode: bool,
    /// Save-state handle for the file on disk; `None` for documents
    /// that did not come from a successful load (sample text, load
    /// errors, fresh empty tabs). Saving those goes through Save As.
    doc: Option<Document>,
    /// The source as of load / last successful save.
    saved_source: String,
}

impl DocTab {
    fn from_document(doc: Document) -> Self {
        let path = doc.path().to_path_buf();
        let source = doc.content().to_string();
        let saved_source = source.clone();
        let blocks = parse_blocks(&source);
        Self {
            title: tab_title(Some(&path)),
            path: Some(path),
            source,
            blocks,
            editing: None,
            edit_buf: String::new(),
            source_mode: false,
            doc: Some(doc),
            saved_source,
        }
    }

    fn detached(path: Option<PathBuf>, source: String) -> Self {
        let title = tab_title(path.as_deref());
        let saved_source = source.clone();
        let blocks = parse_blocks(&source);
        Self {
            path,
            title,
            source,
            blocks,
            editing: None,
            edit_buf: String::new(),
            source_mode: false,
            doc: None,
            saved_source,
        }
    }

    /// Whether the in-memory text differs from the file on disk
    /// (or from the text this tab started with, when detached).
    fn dirty(&self) -> bool {
        self.source != self.saved_source
    }

    fn reparse(&mut self) {
        self.blocks = parse_blocks(&self.source);
    }

    fn begin_edit(&mut self, ctx: &egui::Context, idx: usize) {
        self.edit_buf = self.blocks[idx].text(&self.source).to_string();
        self.editing = Some(idx);
        ctx.memory_mut(|mem| mem.request_focus(edit_id(idx)));
    }

    fn commit_edit(&mut self) {
        if let Some(idx) = self.editing.take() {
            if let Some(block) = self.blocks.get(idx).cloned() {
                let new_source = replace_block(&self.source, &block, &self.edit_buf);
                if new_source != self.source {
                    self.source = new_source;
                    self.reparse();
                }
            }
        }
    }
}

/// Tab label: the file name, or "無題" for a document without a file.
fn tab_title(path: Option<&Path>) -> String {
    match path {
        Some(p) => p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| p.to_string_lossy().into_owned()),
        None => "無題".to_string(),
    }
}

/// Whether two paths refer to the same file for tab de-duplication.
/// Canonicalizes when possible (both files exist), falls back to a
/// literal comparison.
fn same_path(a: &Path, b: &Path) -> bool {
    if a == b {
        return true;
    }
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    }
}

struct SpikeApp {
    tabs: Vec<DocTab>,
    active: usize,
    font_status: String,
    /// Last save result, shown in the toolbar.
    status: String,
    /// Tab waiting on the unsaved-changes confirmation dialog.
    pending_close: Option<usize>,
}

impl SpikeApp {
    fn new(cc: &eframe::CreationContext<'_>, first_tab: DocTab) -> Self {
        // Default to a light color scheme (white background, black text).
        // egui's default is dark, which made Markdown text hard to read.
        cc.egui_ctx.set_visuals(egui::Visuals::light());
        let font_status = install_japanese_font(&cc.egui_ctx);
        Self {
            tabs: vec![first_tab],
            active: 0,
            font_status,
            status: String::new(),
            pending_close: None,
        }
    }

    /// Open `path` in a tab: focus the existing tab if the file is
    /// already open, otherwise load it into a new tab and focus that.
    fn open_path(&mut self, path: &Path) {
        if let Some(idx) = self
            .tabs
            .iter()
            .position(|t| t.path.as_deref().is_some_and(|p| same_path(p, path)))
        {
            self.tabs[self.active].commit_edit();
            self.active = idx;
            return;
        }
        self.tabs[self.active].commit_edit();
        self.tabs.push(load_tab(path));
        self.active = self.tabs.len() - 1;
    }

    /// Close tab `idx`. Closing the last tab replaces it with a fresh
    /// empty document so the window always has one tab.
    fn close_tab(&mut self, idx: usize) {
        if idx >= self.tabs.len() {
            return;
        }
        self.tabs.remove(idx);
        if self.tabs.is_empty() {
            self.tabs.push(DocTab::detached(None, String::new()));
            self.active = 0;
        } else if self.active >= self.tabs.len() {
            self.active = self.tabs.len() - 1;
        } else if self.active > idx {
            self.active -= 1;
        }
    }

    /// "Open" from the File menu / Ctrl+O: pick a file in the native
    /// dialog and open it in a tab (same path as a drag & drop).
    fn open_via_dialog(&mut self) {
        let mut dialog = rfd::FileDialog::new()
            .set_title("開く")
            .add_filter("Markdown", &["md", "markdown"]);
        if let Some(p) = &self.tabs[self.active].path {
            if let Some(d) = p.parent() {
                dialog = dialog.set_directory(d);
            }
        }
        if let Some(path) = dialog.pick_file() {
            self.open_path(&path);
        }
    }

    /// Save tab `idx`. With `save_as == false` and a bound file this is
    /// an overwrite (Ctrl+S); otherwise the native Save As dialog runs.
    /// Results land in `self.status`. A pending block edit is committed
    /// first so the saved text includes it.
    fn save_tab(&mut self, idx: usize, save_as: bool) {
        self.tabs[idx].commit_edit();
        if !save_as && self.tabs[idx].doc.is_some() {
            let tab = &mut self.tabs[idx];
            let text = tab.source.clone();
            let result = tab.doc.as_mut().unwrap().overwrite(text);
            match result {
                Ok(()) => {
                    tab.saved_source = tab.source.clone();
                    self.status = format!("保存しました: {}", tab.title);
                }
                Err(e) => {
                    self.status = format!("保存に失敗: {e}");
                }
            }
            return;
        }
        let (dir, file_name) = match &self.tabs[idx].path {
            Some(p) => (
                p.parent().map(|d| d.to_path_buf()),
                p.file_name().map(|n| n.to_string_lossy().into_owned()),
            ),
            None => (None, None),
        };
        let mut dialog = rfd::FileDialog::new()
            .set_title("名前を付けて保存")
            .add_filter("Markdown", &["md", "markdown"]);
        if let Some(d) = &dir {
            dialog = dialog.set_directory(d);
        }
        dialog = dialog.set_file_name(file_name.as_deref().unwrap_or("無題.md"));
        let Some(new_path) = dialog.save_file() else {
            self.status = "保存をキャンセルしました".to_string();
            return;
        };
        let tab = &mut self.tabs[idx];
        let (bom, newline) = match &tab.doc {
            Some(d) => (d.bom(), d.newline()),
            None => (
                false,
                if tab.source.contains("\r\n") {
                    Newline::CrLf
                } else {
                    Newline::Lf
                },
            ),
        };
        let text = tab.source.clone();
        match Document::write_new(&new_path, &text, bom, newline) {
            Ok(doc) => {
                tab.doc = Some(doc);
                tab.path = Some(new_path);
                tab.title = tab_title(tab.path.as_deref());
                tab.saved_source = tab.source.clone();
                self.status = format!("保存しました: {}", tab.title);
            }
            Err(e) => {
                self.status = format!("保存に失敗: {e}");
            }
        }
    }
}

/// The one scroll area configuration used by this app.
///
/// Flicker fix: with the default `auto_shrink` and on-demand scrollbar,
/// content whose height sits near the viewport height oscillates between
/// two layouts (scrollbar shown -> width shrinks -> wrapping changes ->
/// height changes -> scrollbar hidden -> ...). Every pointer move then
/// repaints an alternating layout, which looks like violent flickering
/// on hover. Reserving the scrollbar space permanently and never
/// shrinking removes the second layout, so the oscillation cannot start.
fn scroll_area() -> egui::ScrollArea {
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
}

fn edit_id(idx: usize) -> egui::Id {
    egui::Id::new(("alt-md-block-edit", idx))
}

impl eframe::App for SpikeApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // Enforce the light scheme every frame. A one-shot set_visuals in
        // `new` proved unreliable in the field (2026-12-22: the deployed
        // build still rendered dark), so pin both the theme preference and
        // the visuals here, where nothing can override them afterwards.
        ctx.set_theme(egui::ThemePreference::Light);
        ctx.set_visuals(egui::Visuals::light());
        // Paint the window background ourselves. This app renders into the
        // root Ui without panels, and a bare root Ui paints no background:
        // the renderer's black clear color showed through (black window,
        // dark-on-black text) and every hover-triggered repaint flashed
        // that black, which read as violent flickering. Field-verified on
        // 2026-12-22 via a screenshot of the deployed fix2 build.
        let bg = egui::Visuals::light().panel_fill;
        ui.painter().rect_filled(ui.max_rect(), egui::CornerRadius::ZERO, bg);

        // Drag & drop: open each dropped file as a new tab. While files
        // hover over the window, show a hint overlay.
        let (dropped, hovering) = ctx.input(|i| {
            (
                i.raw
                    .dropped_files
                    .iter()
                    .map(|f| f.path().to_path_buf())
                    .collect::<Vec<_>>(),
                !i.raw.hovered_files.is_empty(),
            )
        });
        for path in &dropped {
            self.open_path(path);
        }
        if hovering {
            let rect = ui.max_rect();
            ui.painter().rect_filled(
                rect,
                egui::CornerRadius::ZERO,
                egui::Color32::from_rgba_unmultiplied(0, 120, 110, 40),
            );
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "ドロップで開く",
                egui::FontId::proportional(28.0),
                egui::Color32::from_rgb(0, 90, 82),
            );
        }

        // File menu (Notepad-style menu bar): Open / Overwrite save /
        // Save As live here. Menu clicks only set flags; the dialogs and
        // saves run after the menu has closed.
        let mut menu_open = false;
        let mut menu_save = false;
        let mut menu_save_as = false;
        ui.horizontal(|ui| {
            ui.menu_button("ファイル", |ui| {
                if ui.button("開く...").clicked() {
                    menu_open = true;
                    ui.close();
                }
                ui.separator();
                if ui.button("上書き保存").clicked() {
                    menu_save = true;
                    ui.close();
                }
                if ui.button("名前を付けて保存...").clicked() {
                    menu_save_as = true;
                    ui.close();
                }
            });
        });
        ui.separator();
        if menu_open {
            self.open_via_dialog();
        }
        if menu_save {
            self.save_tab(self.active, false);
        }
        if menu_save_as {
            self.save_tab(self.active, true);
        }

        // Shortcuts: Ctrl+O (open), Ctrl+S / Ctrl+Shift+S (save).
        let (open_now, save_now, save_as_now) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::O) && i.modifiers.ctrl,
                i.key_pressed(egui::Key::S) && i.modifiers.ctrl && !i.modifiers.shift,
                i.key_pressed(egui::Key::S) && i.modifiers.ctrl && i.modifiers.shift,
            )
        });
        if open_now {
            self.open_via_dialog();
        }
        if save_now {
            self.save_tab(self.active, false);
        }
        if save_as_now {
            self.save_tab(self.active, true);
        }

        // Tab bar. Actions are collected first and applied after the
        // loop so the iteration never races the mutation.
        let mut switch_to: Option<usize> = None;
        let mut close: Option<usize> = None;
        egui::ScrollArea::horizontal()
            .id_salt("alt-md-tab-bar")
            .auto_shrink([false, true])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (i, tab) in self.tabs.iter().enumerate() {
                        let selected = i == self.active;
                        let text = if tab.dirty() {
                            format!("● {}", tab.title)
                        } else {
                            tab.title.clone()
                        };
                        let label = if selected {
                            egui::RichText::new(text).strong()
                        } else {
                            egui::RichText::new(text)
                        };
                        if ui.selectable_label(selected, label).clicked() {
                            switch_to = Some(i);
                        }
                        if ui.small_button("×").on_hover_text("タブを閉じる").clicked() {
                            close = Some(i);
                        }
                        ui.separator();
                    }
                });
            });
        if let Some(idx) = close {
            if idx == self.active {
                self.tabs[idx].commit_edit();
            }
            if self.tabs[idx].dirty() {
                // Unsaved changes: ask first (dialog below).
                self.pending_close = Some(idx);
            } else {
                self.close_tab(idx);
            }
        } else if let Some(idx) = switch_to {
            if idx != self.active {
                self.tabs[self.active].commit_edit();
                self.active = idx;
            }
        }

        // Toolbar for the active tab (mode toggle, font name, status).
        // Save actions live in the File menu above.
        {
            let tab = &mut self.tabs[self.active];
            ui.horizontal(|ui| {
                let label = if tab.source_mode {
                    "ブロック表示"
                } else {
                    "全文ソース"
                };
                if ui.button(label).clicked() {
                    if tab.source_mode {
                        // Leaving source mode: re-derive the block index.
                        tab.editing = None;
                        tab.reparse();
                    }
                    tab.source_mode = !tab.source_mode;
                }
                ui.label(format!("フォント: {}", self.font_status));
                if let Some(idx) = tab.editing {
                    ui.label(format!("編集中: ブロック {idx}"));
                }
                if !self.status.is_empty() {
                    ui.label(&self.status);
                }
            });
        }
        ui.separator();

        // Unsaved-changes confirmation for a tab close. Rendered here,
        // before the content section, so it also appears in source mode.
        if let Some(idx) = self.pending_close {
            if idx >= self.tabs.len() {
                self.pending_close = None;
            } else {
                let title = self.tabs[idx].title.clone();
                let mut action: Option<&'static str> = None;
                egui::Window::new("未保存の変更")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                    .show(&ctx, |ui| {
                        ui.label(format!("「{title}」には未保存の変更があります。"));
                        ui.horizontal(|ui| {
                            if ui.button("保存して閉じる").clicked() {
                                action = Some("save");
                            }
                            if ui.button("保存しないで閉じる").clicked() {
                                action = Some("discard");
                            }
                            if ui.button("キャンセル").clicked() {
                                action = Some("cancel");
                            }
                        });
                    });
                match action {
                    Some("save") => {
                        self.pending_close = None;
                        self.save_tab(idx, false);
                        if !self.tabs[idx].dirty() {
                            self.close_tab(idx);
                        }
                    }
                    Some("discard") => {
                        self.pending_close = None;
                        self.close_tab(idx);
                    }
                    Some("cancel") => {
                        self.pending_close = None;
                    }
                    _ => {}
                }
            }
        }

        let tab = &mut self.tabs[self.active];

        if tab.source_mode {
            scroll_area().show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut tab.source)
                        .desired_width(f32::INFINITY)
                        .font(egui::TextStyle::Monospace),
                );
            });
            return;
        }

        let mut commit = false;
        let mut start_edit: Option<usize> = None;
        scroll_area().show(ui, |ui| {
            for (i, block) in tab.blocks.clone().iter().enumerate() {
                if tab.editing == Some(i) {
                    let out = egui::TextEdit::multiline(&mut tab.edit_buf)
                        .id(edit_id(i))
                        .desired_width(f32::INFINITY)
                        .show(ui);
                    if out.response.lost_focus() {
                        commit = true;
                    }
                } else if render_block(ui, i, block, &tab.source).clicked() {
                    start_edit = Some(i);
                }
                ui.add_space(4.0);
            }
        });
        if commit {
            tab.commit_edit();
        }
        if let Some(i) = start_edit {
            if tab.editing.is_some() {
                tab.commit_edit();
            }
            if i < tab.blocks.len() {
                tab.begin_edit(&ctx, i);
            }
        }
    }
}

/// Render one block as (mostly) plain labels inside a frame and return a
/// click response covering the whole block area.
fn render_block(ui: &mut egui::Ui, idx: usize, block: &Block, source: &str) -> egui::Response {
    let text = block.text(source);
    let frame = egui::Frame::new().inner_margin(egui::Margin::symmetric(6, 3));
    let inner = frame.show(ui, |ui| {
        match &block.kind {
            BlockKind::Heading(level) => {
                let size = match level {
                    1 => 30.0,
                    2 => 24.0,
                    3 => 20.0,
                    _ => 17.0,
                };
                ui.label(egui::RichText::new(plain_text(text)).size(size).strong());
            }
            BlockKind::Paragraph => {
                ui.label(plain_text(text));
            }
            BlockKind::BlockQuote => {
                ui.label(egui::RichText::new(plain_text(text)).italics().weak());
            }
            BlockKind::CodeBlock => {
                ui.label(egui::RichText::new(code_inner(text)).monospace());
            }
            BlockKind::List => {
                for line in text.lines() {
                    let trimmed = line.trim_start();
                    if trimmed.is_empty() {
                        continue;
                    }
                    let (marker, content) = split_list_marker(trimmed);
                    ui.label(format!("{marker}{}", plain_text(content)));
                }
            }
            BlockKind::Table => {
                render_table(ui, text);
            }
            BlockKind::Rule => {
                ui.separator();
            }
            _ => {
                ui.label(egui::RichText::new(text).monospace().small());
            }
        }
    });
    ui.interact(
        inner.response.rect,
        egui::Id::new(("alt-md-block", idx)),
        egui::Sense::click(),
    )
}

fn render_table(ui: &mut egui::Ui, text: &str) {
    let (header, rows) = parse_table(text);
    if header.is_empty() {
        ui.label(egui::RichText::new(text).monospace());
        return;
    }
    // TableBuilder wants a bounded height; inside a ScrollArea we give it
    // exactly header + rows so it cannot claim the whole scroll area.
    let height = 24.0 + 20.0 * rows.len() as f32;
    ui.allocate_ui(egui::vec2(ui.available_width(), height), |ui| {
        let mut builder = egui_extras::TableBuilder::new(ui).striped(true);
        for _ in &header {
            builder = builder.column(egui_extras::Column::auto());
        }
        builder
            .header(22.0, |mut h| {
                for cell in &header {
                    h.col(|ui| {
                        ui.strong(cell);
                    });
                }
            })
            .body(|mut body| {
                for row in &rows {
                    body.row(19.0, |mut r| {
                        for col in 0..header.len() {
                            let cell = row.get(col).map(String::as_str).unwrap_or("");
                            r.col(|ui| {
                                ui.label(cell);
                            });
                        }
                    });
                }
            });
    });
}

/// Split a GFM table block into (header cells, body rows).
fn parse_table(text: &str) -> (Vec<String>, Vec<Vec<String>>) {
    fn split_row(line: &str) -> Vec<String> {
        line.trim()
            .trim_matches('|')
            .split('|')
            .map(|c| c.trim().to_string())
            .collect()
    }
    let mut lines = text.lines().filter(|l| l.trim_start().starts_with('|'));
    let header = lines.next().map(split_row).unwrap_or_default();
    let _delimiter = lines.next();
    let rows = lines.map(split_row).collect();
    (header, rows)
}

/// Strip the list marker from one list source line, returning a display
/// marker (bullet / checkbox) and the remaining content.
fn split_list_marker(line: &str) -> (&'static str, &str) {
    if let Some(rest) = line.strip_prefix("- [ ] ") {
        ("☐ ", rest)
    } else if let Some(rest) = line
        .strip_prefix("- [x] ")
        .or_else(|| line.strip_prefix("- [X] "))
    {
        ("☑ ", rest)
    } else if let Some(rest) = line
        .strip_prefix("- ")
        .or_else(|| line.strip_prefix("* "))
        .or_else(|| line.strip_prefix("+ "))
    {
        ("• ", rest)
    } else if line
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_digit())
    {
        match line.find(". ") {
            Some(p) => ("", &line[p + 2..]),
            None => ("", line),
        }
    } else {
        ("", line)
    }
}

/// Extract the code text from a fenced code block's source.
fn code_inner(text: &str) -> String {
    let text = text.trim_end_matches('\n');
    if let Some(rest) = text.strip_prefix("```") {
        if let Some(pos) = rest.find('\n') {
            let body = &rest[pos + 1..];
            return body
                .strip_suffix("```")
                .unwrap_or(body)
                .trim_end_matches('\n')
                .to_string();
        }
    }
    text.to_string()
}

/// Concatenate the human-readable text of a Markdown fragment
/// (markers dropped; good enough for spike labels).
fn plain_text(markdown: &str) -> String {
    let mut out = String::new();
    for event in Parser::new_ext(markdown, crate::block_index::parser_options()) {
        match event {
            Event::Text(t) | Event::Code(t) | Event::Html(t) | Event::InlineHtml(t) => {
                out.push_str(&t);
            }
            Event::SoftBreak => out.push(' '),
            Event::HardBreak => out.push('\n'),
            _ => {}
        }
    }
    out
}

/// Load a Japanese system font into egui (its bundled fonts have no CJK).
/// Linux candidates are tried first-class here; the Windows candidates are
/// listed for the real target platform (Yu Gothic UI / Meiryo / MS Gothic).
/// TTC files: face index 0 is the Japanese face in both Noto Sans CJK and
/// Yu Gothic collections.
///
/// Returns the font's display name only (no file path): the name is what
/// the toolbar shows. The resolved path is logged to stderr instead.
fn install_japanese_font(ctx: &egui::Context) -> String {
    const CANDIDATES: &[(&str, &str)] = &[
        // Linux: Noto Sans CJK / Noto Sans JP / IPA
        ("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", "Noto Sans CJK"),
        ("/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc", "Noto Sans CJK"),
        ("/usr/share/fonts/opentype/noto/NotoSansJP-Regular.otf", "Noto Sans JP"),
        ("/usr/share/fonts/truetype/noto/NotoSansJP-Regular.otf", "Noto Sans JP"),
        ("/usr/share/fonts/truetype/ipafont/ipag.ttf", "IPA Gothic"),
        ("/usr/share/fonts/opentype/ipafont/ipag.ttf", "IPA Gothic"),
        // Windows: Yu Gothic UI / Yu Gothic / Meiryo / MS Gothic
        (r"C:\Windows\Fonts\YuGothM.ttc", "Yu Gothic UI"),
        (r"C:\Windows\Fonts\YuGothR.ttc", "Yu Gothic UI"),
        (r"C:\Windows\Fonts\meiryo.ttc", "Meiryo"),
        (r"C:\Windows\Fonts\msgothic.ttc", "MS Gothic"),
    ];
    for (path, name) in CANDIDATES {
        if let Ok(bytes) = std::fs::read(path) {
            let mut font_data = egui::FontData::from_owned(bytes);
            font_data.index = 0; // TTC: Japanese face
            let mut fonts = egui::FontDefinitions::default();
            fonts
                .font_data
                .insert(name.to_string(), std::sync::Arc::new(font_data));
            if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                family.insert(0, name.to_string());
            }
            if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
                family.push(name.to_string());
            }
            ctx.set_fonts(fonts);
            eprintln!("[alt-md] font: {name} ({path})");
            return name.to_string();
        }
    }
    "日本語フォントが見つかりませんでした".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_title_uses_file_name_only() {
        assert_eq!(tab_title(Some(Path::new("/a/b/note.md"))), "note.md");
        assert_eq!(tab_title(Some(Path::new("note.md"))), "note.md");
        assert_eq!(tab_title(None), "無題");
    }

    #[test]
    fn dirty_tracks_source_against_saved() {
        let mut tab = DocTab::detached(None, "# A\n".to_string());
        assert!(!tab.dirty());
        tab.source = "# A\n\nedited\n".to_string();
        assert!(tab.dirty());
        tab.saved_source = tab.source.clone();
        assert!(!tab.dirty());
    }

    #[test]
    fn same_path_matches_identical_and_existing() {
        let p = Path::new("Cargo.toml");
        assert!(same_path(p, p));
        assert!(same_path(p, Path::new("./Cargo.toml")));
        assert!(!same_path(p, Path::new("Cargo.lock")));
    }
}
