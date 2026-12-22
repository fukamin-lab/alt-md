// Embed the application icon (assets/icon.ico) into the Windows executable
// as a Win32 resource, so Explorer, the desktop shortcut, Alt-Tab and the
// taskbar all show it. No build dependencies: this invokes a windres
// compiler directly (part of the MinGW / llvm-mingw toolchain used to build
// the Windows binary). On non-Windows targets this is a no-op.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=build.rs");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let ico = manifest_dir.join("assets").join("icon.ico");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    // Resource script with an absolute icon path so windres finds it
    // regardless of its working directory. Backslashes must be escaped.
    let ico_rc = ico.to_string_lossy().replace('\\', "\\\\");
    let rc_path = out_dir.join("icon.rc");
    std::fs::write(&rc_path, format!("1 ICON \"{ico_rc}\"\n")).expect("write icon.rc");

    let obj_path = out_dir.join("icon.o");
    let candidates: Vec<String> = env::var("WINDRES")
        .into_iter()
        .chain(["x86_64-w64-mingw32-windres", "windres"].map(String::from))
        .collect();
    let mut last_err = None;
    let mut compiled = false;
    for tool in &candidates {
        match Command::new(tool)
            .arg(&rc_path)
            .arg("-O")
            .arg("coff")
            .arg("-o")
            .arg(&obj_path)
            .status()
        {
            Ok(status) if status.success() => {
                compiled = true;
                break;
            }
            Ok(status) => last_err = Some(format!("{tool} exited with {status}")),
            Err(e) => last_err = Some(format!("{tool}: {e}")),
        }
    }
    assert!(
        compiled,
        "failed to compile the icon resource with windres (tried {candidates:?}): {}",
        last_err.unwrap_or_default()
    );

    println!("cargo:rustc-link-arg-bins={}", obj_path.display());
}
