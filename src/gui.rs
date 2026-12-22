//! Minimal eframe GUI for Alt-md (integrated from the GUI spike).
//!
//! What it proves (compile + headless smoke level):
//! * blocks from `alt_md::block_index` are rendered as labels,
//! * clicking a block swaps *only that block* into a standard egui
//!   `TextEdit` holding the block's Markdown source; losing focus writes
//!   the buffer back through `replace_block` (all other bytes untouched),
//! * a full-source mode (one `TextEdit` for the whole document) exists as
//!   the fallback editing surface,
//! * a Japanese system font is loaded at startup (egui ships no CJK font).
//!
//! Headless check without a display:
//!   alt-md --blocks [file.md]   # print the block index + round-trip check
//!
//! Real interactive verification (IME, click feel, layout) is a
//! Windows-desktop task and intentionally not claimed here.

use eframe::egui;
use crate::block_index::{parse_blocks, replace_block, Block, BlockKind};
use pulldown_cmark::{Event, Parser};

pub fn run(args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
    let file_arg = args.iter().find(|a| !a.starts_with("--")).cloned();
    let initial = match &file_arg {
        Some(path) => std::fs::read_to_string(path)
            .unwrap_or_else(|e| format!("# 読み込み失敗\n\n{path}: {e}\n")),
        None => crate::SAMPLE_MD.to_string(),
    };

    if args.iter().any(|a| a == "--blocks") {
        let blocks = parse_blocks(&initial);
        println!("{} blocks", blocks.len());
        for (i, b) in blocks.iter().enumerate() {
            println!("[{i}] {:?} range={:?} span={:?}", b.kind, b.range, b.span);
            println!("    {:?}", b.text(&initial));
        }
        let rebuilt = crate::block_index::reconstruct(&initial, &blocks);
        println!("roundtrip identical: {}", rebuilt == initial);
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
        Box::new(|cc| Ok(Box::new(SpikeApp::new(cc, initial)))),
    )?;
    Ok(())
}

struct SpikeApp {
    source: String,
    blocks: Vec<Block>,
    editing: Option<usize>,
    edit_buf: String,
    source_mode: bool,
    font_status: String,
}

impl SpikeApp {
    fn new(cc: &eframe::CreationContext<'_>, source: String) -> Self {
        // Default to a light color scheme (white background, black text).
        // egui's default is dark, which made Markdown text hard to read.
        cc.egui_ctx.set_visuals(egui::Visuals::light());
        let font_status = install_japanese_font(&cc.egui_ctx);
        eprintln!("[alt-md] font: {font_status}");
        let blocks = parse_blocks(&source);
        Self {
            source,
            blocks,
            editing: None,
            edit_buf: String::new(),
            source_mode: false,
            font_status,
        }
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

        ui.horizontal(|ui| {
            let label = if self.source_mode {
                "ブロック表示"
            } else {
                "全文ソース"
            };
            if ui.button(label).clicked() {
                if self.source_mode {
                    // Leaving source mode: re-derive the block index.
                    self.editing = None;
                    self.reparse();
                }
                self.source_mode = !self.source_mode;
            }
            ui.label(format!("フォント: {}", self.font_status));
            if let Some(idx) = self.editing {
                ui.label(format!("編集中: ブロック {idx}"));
            }
        });
        ui.separator();

        if self.source_mode {
            scroll_area().show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut self.source)
                        .desired_width(f32::INFINITY)
                        .font(egui::TextStyle::Monospace),
                );
            });
            return;
        }

        let mut commit = false;
        let mut start_edit: Option<usize> = None;
        scroll_area().show(ui, |ui| {
            for (i, block) in self.blocks.clone().iter().enumerate() {
                if self.editing == Some(i) {
                    let out = egui::TextEdit::multiline(&mut self.edit_buf)
                        .id(edit_id(i))
                        .desired_width(f32::INFINITY)
                        .show(ui);
                    if out.response.lost_focus() {
                        commit = true;
                    }
                } else if render_block(ui, i, block, &self.source).clicked() {
                    start_edit = Some(i);
                }
                ui.add_space(4.0);
            }
        });
        if commit {
            self.commit_edit();
        }
        if let Some(i) = start_edit {
            if self.editing.is_some() {
                self.commit_edit();
            }
            if i < self.blocks.len() {
                self.begin_edit(&ctx, i);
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
            return format!("{name} ({path})");
        }
    }
    "日本語フォントが見つかりませんでした".to_string()
}
