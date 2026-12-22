//! Alt-md: an ultra-light Markdown editor in pure Rust (egui), with a
//! built-in MCP server (rmcp) so AI tools can read and edit the same file.
//!
//! The core idea (design sections 7-2 / 8-1): the Markdown source text is
//! the single source of truth. pulldown-cmark's offset iterator gives us a
//! top-level *block index*; untouched blocks are never re-serialized, so
//! opening/editing a file cannot silently rewrite it.
//!
//! Modules:
//! - `block_index`: top-level block index (range + span) over the source.
//! - `gui`: the egui editor (block-level Live Preview + full-source mode).
//! - `document`: single-file document model used by the MCP server
//!   (atomic saves, external-modification conflict detection).
//! - `mcp`: the stdio MCP server (`alt-md --mcp <file>`).
//! - `assoc`: Windows file-association registration under HKCU
//!   (`alt-md --register-assoc` / `--unregister-assoc`, design 6-2).

pub mod assoc;
pub mod block_index;
pub mod document;
pub mod gui;
pub mod mcp;

/// Sample Japanese document used by the tests and as the GUI's default text.
/// Contains headings, a paragraph with bold/italic/inline code/a link,
/// bullet + task lists, a blockquote, a fenced code block, a GFM table,
/// and a horizontal rule.
pub const SAMPLE_MD: &str = r##"# 見出しレベル1

これは最初の段落です。**太字**と*斜体*と`インラインコード`、それに[リンク](https://example.com)を含みます。

## 見出しレベル2

- 箇条書きの項目1
- 箇条書きの項目2
  - ネストした項目

- [ ] 未完了タスク
- [x] 完了タスク

> 引用ブロックです。
> 二行目です。

```rust
fn main() {
    println!("こんにちは");
}
```

| 列A | 列B | 列C |
| --- | ---: | :---: |
| あ | 1 | 中央 |
| い | 2 | 中央 |

---

最後の段落です。
"##;
