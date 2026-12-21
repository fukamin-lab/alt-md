//! Block index over a Markdown source string.
//!
//! Built from pulldown-cmark's `into_offset_iter()`: every top-level block
//! (a `Tag` opened at nesting depth 0, or a standalone block-level event such
//! as a thematic break) is recorded with two byte ranges:
//!
//! * `range` — the range the parser reports for the block itself
//!   (e.g. for a heading, `# Title` without the following blank lines).
//! * `span` — `range.start .. start of the next block` (or end of input).
//!   The span additionally owns the separator whitespace/newlines that
//!   follow the block, so `prefix + all spans` reproduces the input
//!   byte-for-byte even though `range`s alone leave gaps.
//!
//! Editing model: replacing a block means splicing new text into its
//! `range` only (see [`replace_block`]). Every other block's bytes are
//! copied through untouched — that is the property the byte-identity
//! tests in `tests/block_index_tests.rs` pin down.

use pulldown_cmark::{Event, Options, Parser, Tag};
use std::ops::Range;

/// Kind of a top-level block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockKind {
    Heading(u8),
    Paragraph,
    BlockQuote,
    CodeBlock,
    List,
    Table,
    Rule,
    HtmlBlock,
    FootnoteDefinition,
    MetadataBlock,
    /// Anything else pulldown-cmark reports at the top level; keeps the
    /// debug name of the tag so new block types show up in diagnostics.
    Other(String),
}

/// One top-level block of the document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub kind: BlockKind,
    /// Parser-reported byte range of the block content.
    pub range: Range<usize>,
    /// `range` extended to the next block's start (owns trailing separators).
    pub span: Range<usize>,
}

impl Block {
    /// The block's own source text (without trailing separator lines).
    pub fn text<'a>(&self, source: &'a str) -> &'a str {
        &source[self.range.clone()]
    }

    /// The block's source text including the separators that follow it.
    pub fn span_text<'a>(&self, source: &'a str) -> &'a str {
        &source[self.span.clone()]
    }
}

/// Parser options: CommonMark + the GFM extensions the editor cares about
/// (tables are the one the block index must detect; task lists and
/// strikethrough change block/inline structure, footnotes add a block kind).
pub fn parser_options() -> Options {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_FOOTNOTES);
    options
}

fn kind_of(tag: &Tag) -> BlockKind {
    match tag {
        Tag::Heading { level, .. } => BlockKind::Heading(*level as u8),
        Tag::Paragraph => BlockKind::Paragraph,
        Tag::BlockQuote(_) => BlockKind::BlockQuote,
        Tag::CodeBlock(_) => BlockKind::CodeBlock,
        Tag::List(_) => BlockKind::List,
        Tag::Table(_) => BlockKind::Table,
        Tag::HtmlBlock => BlockKind::HtmlBlock,
        Tag::FootnoteDefinition(_) => BlockKind::FootnoteDefinition,
        Tag::MetadataBlock(_) => BlockKind::MetadataBlock,
        other => BlockKind::Other(format!("{other:?}")),
    }
}

/// Parse `source` and return its top-level blocks in document order.
pub fn parse_blocks(source: &str) -> Vec<Block> {
    let parser = Parser::new_ext(source, parser_options()).into_offset_iter();

    let mut blocks: Vec<Block> = Vec::new();
    let mut depth = 0usize;
    // (kind, start) of the top-level block currently being walked.
    let mut current: Option<(BlockKind, usize)> = None;

    for (event, range) in parser {
        match event {
            Event::Start(tag) => {
                if depth == 0 {
                    current = Some((kind_of(&tag), range.start));
                }
                depth += 1;
            }
            Event::End(_) => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    if let Some((kind, start)) = current.take() {
                        blocks.push(Block {
                            kind,
                            range: start..range.end,
                            span: start..range.end, // fixed up below
                        });
                    }
                }
            }
            // Standalone block-level events (no Start/End pair).
            Event::Rule => {
                if depth == 0 {
                    blocks.push(Block {
                        kind: BlockKind::Rule,
                        range: range.clone(),
                        span: range,
                    });
                }
            }
            Event::Html(_) => {
                // An HTML block is normally wrapped in Start/End(HtmlBlock);
                // a bare Html event at depth 0 is treated as its own block.
                if depth == 0 {
                    blocks.push(Block {
                        kind: BlockKind::HtmlBlock,
                        range: range.clone(),
                        span: range,
                    });
                }
            }
            _ => {}
        }
    }

    // Extend each span to the next block's start so the spans tile the
    // whole document (together with the prefix before the first block).
    for i in 0..blocks.len() {
        let end = blocks
            .get(i + 1)
            .map(|next| next.range.start)
            .unwrap_or(source.len());
        blocks[i].span.end = end;
    }

    blocks
}

/// Byte range before the first block (usually empty).
pub fn prefix_range(blocks: &[Block], source_len: usize) -> Range<usize> {
    0..blocks.first().map(|b| b.range.start).unwrap_or(source_len)
}

/// Rebuild a document from its prefix + block spans.
/// For blocks produced by [`parse_blocks`] this is byte-identical to the
/// original source.
pub fn reconstruct(source: &str, blocks: &[Block]) -> String {
    let mut out = String::with_capacity(source.len());
    out.push_str(&source[prefix_range(blocks, source.len())]);
    for block in blocks {
        out.push_str(block.span_text(source));
    }
    out
}

/// Return a new document in which `block`'s content range has been
/// replaced by `new_text`. All other bytes — including the separators
/// around every block — are copied through unchanged.
pub fn replace_block(source: &str, block: &Block, new_text: &str) -> String {
    let mut out = String::with_capacity(
        source.len() - (block.range.end - block.range.start) + new_text.len(),
    );
    out.push_str(&source[..block.range.start]);
    out.push_str(new_text);
    out.push_str(&source[block.range.end..]);
    out
}
