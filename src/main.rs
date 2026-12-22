//! Alt-md entry point.
//!
//! Usage:
//!   alt-md [file.md]        Open the egui editor (optionally with a file).
//!   alt-md --blocks [file]  Headless: print the block index + round-trip check.
//!   alt-md --mcp <file.md>  Run as a stdio MCP server for exactly one file.
//!   alt-md --register-assoc    (Windows) Register .md/.markdown association in HKCU.
//!   alt-md --unregister-assoc  (Windows) Remove that registration.

use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.first().map(|a| a == "--register-assoc") == Some(true) {
        alt_md::assoc::register()?;
        return Ok(());
    }

    if args.first().map(|a| a == "--unregister-assoc") == Some(true) {
        alt_md::assoc::unregister()?;
        return Ok(());
    }

    if args.first().map(|a| a == "--mcp") == Some(true) {
        let Some(path) = args.get(1) else {
            eprintln!("usage: alt-md --mcp <path-to-file.md>");
            std::process::exit(2);
        };
        let runtime = tokio::runtime::Runtime::new()?;
        runtime.block_on(alt_md::mcp::run(PathBuf::from(path)))?;
        return Ok(());
    }

    alt_md::gui::run(args)
}
