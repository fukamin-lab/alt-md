//! Byte-identity tests for the block index (spike verification items):
//! (a) prefix + block spans reconstruct the original byte-for-byte,
//! (b) replacing one block leaves every other block's bytes unchanged,
//! (c) a GFM table is detected as a Table block.

use alt_md::block_index::{parse_blocks, reconstruct, replace_block, BlockKind};
use alt_md::SAMPLE_MD;

#[test]
fn a_spans_reconstruct_original_byte_for_byte() {
    let blocks = parse_blocks(SAMPLE_MD);
    assert!(!blocks.is_empty(), "sample should produce blocks");

    let rebuilt = reconstruct(SAMPLE_MD, &blocks);
    assert_eq!(
        rebuilt.as_bytes(),
        SAMPLE_MD.as_bytes(),
        "prefix + spans must reproduce the input byte-for-byte"
    );

    // Spans must tile the document without overlap and in order.
    let mut cursor = 0;
    for block in &blocks {
        assert_eq!(block.span.start, cursor, "spans must be contiguous");
        assert!(block.range.start >= block.span.start);
        assert!(block.range.end <= block.span.end);
        cursor = block.span.end;
    }
    assert_eq!(cursor, SAMPLE_MD.len());
}

#[test]
fn b_replacing_one_block_keeps_other_blocks_byte_identical() {
    let blocks = parse_blocks(SAMPLE_MD);

    // Edit the first paragraph block.
    let target = blocks
        .iter()
        .position(|b| b.kind == BlockKind::Paragraph)
        .expect("sample has a paragraph");
    let replacement = "差し替えた段落です。**強調**も含みます。";
    let edited = replace_block(SAMPLE_MD, &blocks[target], replacement);

    // The edited document parses into the same number of blocks, and every
    // block except the target has exactly the same source text as before.
    let blocks_after = parse_blocks(&edited);
    assert_eq!(blocks.len(), blocks_after.len());
    for (i, (before, after)) in blocks.iter().zip(blocks_after.iter()).enumerate() {
        assert_eq!(before.kind, after.kind, "block {i} kind changed");
        if i == target {
            // pulldown-cmark's block range includes the trailing newline of
            // the block's last line, so the re-parsed target block may carry
            // one trailing '\n' that the replacement string did not have.
            let after_text = after.text(&edited);
            assert!(
                after_text == replacement || after_text == format!("{replacement}\n"),
                "target block should be the replacement (plus at most its line ending), got {after_text:?}"
            );
        } else {
            assert_eq!(
                before.text(SAMPLE_MD).as_bytes(),
                after.text(&edited).as_bytes(),
                "untouched block {i} ({:?}) must stay byte-identical",
                before.kind
            );
        }
    }

    // And the edited document still round-trips byte-for-byte.
    assert_eq!(reconstruct(&edited, &blocks_after), edited);
}

#[test]
fn c_table_block_is_detected() {
    let blocks = parse_blocks(SAMPLE_MD);
    let tables: Vec<_> = blocks
        .iter()
        .filter(|b| b.kind == BlockKind::Table)
        .collect();
    assert_eq!(tables.len(), 1, "sample has exactly one GFM table");
    let text = tables[0].text(SAMPLE_MD);
    assert!(text.contains("列A"), "table block should contain its header");
    assert!(text.contains("中央"), "table block should contain its rows");
}

#[test]
fn sample_block_kinds_cover_the_basics() {
    let blocks = parse_blocks(SAMPLE_MD);
    let kinds: Vec<&BlockKind> = blocks.iter().map(|b| &b.kind).collect();
    assert!(kinds.contains(&&BlockKind::Heading(1)));
    assert!(kinds.contains(&&BlockKind::Heading(2)));
    assert!(kinds.contains(&&BlockKind::Paragraph));
    assert!(kinds.contains(&&BlockKind::List));
    assert!(kinds.contains(&&BlockKind::BlockQuote));
    assert!(kinds.contains(&&BlockKind::CodeBlock));
    assert!(kinds.contains(&&BlockKind::Rule));
}
