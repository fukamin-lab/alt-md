//! Alt-md entry point.
//!
//! Usage:
//!   alt-md [file.md]        Open the egui editor (optionally with a file).
//!   alt-md --blocks [file]  Headless: print the block index + round-trip check.
//!   alt-md --mcp <file.md>  Run as a stdio MCP server for exactly one file.
//!   alt-md --register-assoc    (Windows) Register .md/.markdown association in HKCU.
//!   alt-md --unregister-assoc  (Windows) Remove that registration.

// GUI subsystem on Windows: double-clicking the exe must not open a
// console window next to the editor. CLI modes below re-attach to the
// parent console first, so their printed output stays visible when run
// from a terminal. stdio pipes (MCP) are inherited handles and are not
// affected by the subsystem or by AttachConsole.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::path::PathBuf;

/// Attach to the parent process's console (Windows, CLI modes only).
#[cfg(windows)]
fn attach_parent_console() {
    const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
    extern "system" {
        fn AttachConsole(dw_process_id: u32) -> i32;
    }
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

#[cfg(not(windows))]
fn attach_parent_console() {}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let cli_mode = args.first().map(|a| a.starts_with("--")) == Some(true);
    if cli_mode {
        attach_parent_console();
    }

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
