//! Alt-md MCP server: a stdio MCP server (official rmcp SDK) that exposes
//! read/write tools for exactly one Markdown file.
//!
//! Usage: alt-md --mcp <path-to-file.md>
//!
//! stdout is reserved for the MCP protocol; all diagnostics go to stderr.

use std::path::PathBuf;
use std::sync::Arc;

use crate::document::Document;
use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig},
    schemars, tool, tool_handler, tool_router,
    transport::stdio,
};
use serde::Deserialize;
use tokio::sync::Mutex;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct GetTextParams {
    /// Byte offset to start from (default: 0).
    start: Option<usize>,
    /// Byte offset to end at, exclusive (default: end of document).
    end: Option<usize>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct GetSectionParams {
    /// Plain text of the heading whose section should be returned.
    heading: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct ReplaceRangeParams {
    /// Byte offset of the start of the range to replace.
    start: usize,
    /// Byte offset of the end of the range to replace (exclusive).
    end: usize,
    /// Replacement text.
    text: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct ReplaceSectionParams {
    /// Plain text of the heading whose section should be replaced.
    heading: String,
    /// New Markdown source for the whole section (including its heading).
    text: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct InsertParams {
    /// Byte offset at which to insert the text.
    offset: usize,
    /// Text to insert.
    text: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct SearchReplaceParams {
    /// Exact string to find. Must occur exactly once in the document.
    search: String,
    /// Replacement text.
    replacement: String,
}

fn ok(text: String) -> CallToolResult {
    CallToolResult::success(vec![ContentBlock::text(text)])
}

fn err(message: String) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(message)])
}

#[derive(Clone)]
struct MdServer {
    doc: Arc<Mutex<Document>>,
    tool_router: ToolRouter<Self>,
}

impl MdServer {
    fn new(doc: Document) -> Self {
        Self {
            doc: Arc::new(Mutex::new(doc)),
            tool_router: Self::tool_router(),
        }
    }
}

#[tool_router]
impl MdServer {
    #[tool(description = "Get the document text, or the byte range [start, end) of it.")]
    async fn get_text(&self, Parameters(p): Parameters<GetTextParams>) -> CallToolResult {
        let doc = self.doc.lock().await;
        match doc.get_text(p.start, p.end) {
            Ok(t) => ok(t),
            Err(e) => err(e),
        }
    }

    #[tool(description = "List all headings with their level, text, byte offset and section end offset, as JSON.")]
    async fn get_outline(&self) -> CallToolResult {
        let doc = self.doc.lock().await;
        match serde_json::to_string_pretty(&doc.outline()) {
            Ok(json) => ok(json),
            Err(e) => err(format!("failed to serialize outline: {e}")),
        }
    }

    #[tool(description = "Get the full section under a heading (including subsections), by heading text.")]
    async fn get_section(&self, Parameters(p): Parameters<GetSectionParams>) -> CallToolResult {
        let doc = self.doc.lock().await;
        match doc.get_section(&p.heading) {
            Ok(t) => ok(t),
            Err(e) => err(e),
        }
    }

    #[tool(description = "Render the whole document to HTML (GitHub-flavored Markdown).")]
    async fn render_html(&self) -> CallToolResult {
        let doc = self.doc.lock().await;
        ok(doc.render_html())
    }

    #[tool(description = "Replace the byte range [start, end) with new text and save atomically. Fails if the file was modified externally.")]
    async fn replace_range(&self, Parameters(p): Parameters<ReplaceRangeParams>) -> CallToolResult {
        let mut doc = self.doc.lock().await;
        match doc.replace_range(p.start, p.end, &p.text) {
            Ok(()) => ok("ok".to_string()),
            Err(e) => err(e),
        }
    }

    #[tool(description = "Replace the whole section under a heading (including subsections) with new Markdown source and save atomically.")]
    async fn replace_section(
        &self,
        Parameters(p): Parameters<ReplaceSectionParams>,
    ) -> CallToolResult {
        let mut doc = self.doc.lock().await;
        match doc.replace_section(&p.heading, &p.text) {
            Ok(()) => ok("ok".to_string()),
            Err(e) => err(e),
        }
    }

    #[tool(description = "Insert text at a byte offset and save atomically.")]
    async fn insert(&self, Parameters(p): Parameters<InsertParams>) -> CallToolResult {
        let mut doc = self.doc.lock().await;
        match doc.insert(p.offset, &p.text) {
            Ok(()) => ok("ok".to_string()),
            Err(e) => err(e),
        }
    }

    #[tool(description = "Replace an exact string that occurs exactly once in the document, and save atomically. Errors when there are zero or multiple matches.")]
    async fn search_replace(
        &self,
        Parameters(p): Parameters<SearchReplaceParams>,
    ) -> CallToolResult {
        let mut doc = self.doc.lock().await;
        match doc.search_replace(&p.search, &p.replacement) {
            Ok(()) => ok("ok".to_string()),
            Err(e) => err(e),
        }
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for MdServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("alt-md", env!("CARGO_PKG_VERSION")))
            .with_instructions(
                "Read and edit a single Markdown file. All offsets are byte offsets \
                 into the file text. Writes are atomic and refuse to overwrite \
                 external modifications.",
            )
    }
}

/// Run the MCP stdio server for `path` until the client disconnects.
pub async fn run(path: PathBuf) -> anyhow::Result<()> {
    let doc = Document::load(&path).map_err(anyhow::Error::msg)?;
    eprintln!("alt-md: MCP serving {}", path.display());
    let service = MdServer::new(doc).serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
