//! Windows file-association registration (design section 6-2).
//!
//! Alt-md registers itself as a handler for `.md` / `.markdown` entirely
//! under `HKEY_CURRENT_USER` (no administrator rights needed), so a plain
//! zip distribution is enough — no installer. Registration is done by the
//! app itself via:
//!
//! ```text
//! alt-md --register-assoc     write the HKCU association entries
//! alt-md --unregister-assoc   remove exactly those entries again
//! ```
//!
//! What is written (all under HKCU):
//! - `Software\Classes\Alt-md.md` — the ProgID (description, DefaultIcon,
//!   `shell\open\command`).
//! - `Software\Classes\.md\OpenWithProgids` (+ `.markdown`) — adds the
//!   ProgID to the "Open with" candidates. Existing values of other apps
//!   are never touched.
//! - `Software\Classes\Applications\Alt-md.exe\SupportedTypes`.
//! - `Software\Alt-md\Capabilities` (+ `FileAssociations`) and
//!   `Software\RegisteredApplications` — so "Alt-md" shows up in
//!   Settings > Apps > Default apps.
//!
//! The per-user default itself (`...\Explorer\FileExts\.md\UserChoice`)
//! is protected by Windows (hash + UCPD driver) and is only ever *read*
//! here, never written. Making Alt-md the actual default remains a
//! one-time user action in Windows Settings, by design.
//!
//! The registry writes are described as data (`RegOp` plans) built by
//! pure functions, so the plan contents are unit-testable on any OS.
//! The actual registry access is Windows-only; on other platforms the
//! entry points just report that the feature is unsupported.

use std::path::Path;

/// Application display name (RegisteredApplications / Capabilities).
pub const APP_NAME: &str = "Alt-md";
/// Executable file name used in the `Applications\<exe>` key.
pub const EXE_FILE_NAME: &str = "Alt-md.exe";
/// ProgID for Markdown files handled by Alt-md.
pub const PROG_ID: &str = "Alt-md.md";
/// ProgID description shown by Explorer.
pub const PROG_ID_DESCRIPTION: &str = "Markdown ファイル（Alt-md）";
/// ApplicationDescription under Capabilities.
pub const APP_DESCRIPTION: &str = "Markdown ファイルをリッチに開いて編集できる超軽量ツール";
/// Extensions Alt-md registers for (design 6-2: .md primary, .markdown too).
pub const EXTENSIONS: [&str; 2] = [".md", ".markdown"];

const CLASSES_KEY: &str = r"Software\Classes";
const CAPABILITIES_KEY: &str = r"Software\Alt-md\Capabilities";
const APP_KEY: &str = r"Software\Alt-md";
const REGISTERED_APPLICATIONS_KEY: &str = r"Software\RegisteredApplications";

/// One registry operation. Plans are built by pure functions and applied
/// by the Windows implementation, which keeps the plan unit-testable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegOp {
    /// Set a value; `name: None` means the key's default value.
    SetValue {
        key: String,
        name: Option<String>,
        value: String,
    },
    /// Delete one value from a (possibly shared) key.
    DeleteValue { key: String, name: String },
    /// Delete a whole key subtree (only ever used for keys we own).
    DeleteKey { key: String },
}

fn set_default(key: &str, value: &str) -> RegOp {
    RegOp::SetValue {
        key: key.to_string(),
        name: None,
        value: value.to_string(),
    }
}

fn set_named(key: &str, name: &str, value: &str) -> RegOp {
    RegOp::SetValue {
        key: key.to_string(),
        name: Some(name.to_string()),
        value: value.to_string(),
    }
}

/// `shell\open\command` value: `"<exe absolute path>" "%1"`.
pub fn open_command(exe_path: &Path) -> String {
    format!("\"{}\" \"%1\"", exe_path.to_string_lossy())
}

/// `DefaultIcon` value: `"<exe absolute path>",0`.
pub fn icon_value(exe_path: &Path) -> String {
    format!("\"{}\",0", exe_path.to_string_lossy())
}

/// The full list of registry writes performed by `--register-assoc`.
/// Idempotent: applying it twice leaves the same state.
pub fn register_plan(exe_path: &Path) -> Vec<RegOp> {
    let prog_key = format!(r"{CLASSES_KEY}\{PROG_ID}");
    let mut ops = vec![
        set_default(&prog_key, PROG_ID_DESCRIPTION),
        set_default(
            &format!(r"{prog_key}\DefaultIcon"),
            &icon_value(exe_path),
        ),
        set_default(
            &format!(r"{prog_key}\shell\open\command"),
            &open_command(exe_path),
        ),
        set_named(CAPABILITIES_KEY, "ApplicationName", APP_NAME),
        set_named(CAPABILITIES_KEY, "ApplicationDescription", APP_DESCRIPTION),
        set_named(
            REGISTERED_APPLICATIONS_KEY,
            APP_NAME,
            CAPABILITIES_KEY,
        ),
    ];
    for ext in EXTENSIONS {
        // "Open with" candidates. This only *adds* our ProgID value;
        // other apps' values under the same key are left alone.
        ops.push(set_named(
            &format!(r"{CLASSES_KEY}\{ext}\OpenWithProgids"),
            PROG_ID,
            "",
        ));
        ops.push(set_named(
            &format!(r"{CLASSES_KEY}\Applications\{EXE_FILE_NAME}\SupportedTypes"),
            ext,
            "",
        ));
        ops.push(set_named(
            &format!(r"{CAPABILITIES_KEY}\FileAssociations"),
            ext,
            PROG_ID,
        ));
    }
    ops
}

/// The full list of registry removals performed by `--unregister-assoc`.
/// Removes only entries Alt-md owns: whole subtrees are deleted solely
/// for the ProgID key, the `Applications\Alt-md.exe` key and the
/// `Software\Alt-md` key; shared keys (`OpenWithProgids`,
/// `RegisteredApplications`) lose only our own value.
pub fn unregister_plan() -> Vec<RegOp> {
    let mut ops = vec![
        RegOp::DeleteKey {
            key: format!(r"{CLASSES_KEY}\{PROG_ID}"),
        },
        RegOp::DeleteKey {
            key: format!(r"{CLASSES_KEY}\Applications\{EXE_FILE_NAME}"),
        },
        RegOp::DeleteKey {
            key: APP_KEY.to_string(),
        },
        RegOp::DeleteValue {
            key: REGISTERED_APPLICATIONS_KEY.to_string(),
            name: APP_NAME.to_string(),
        },
    ];
    for ext in EXTENSIONS {
        ops.push(RegOp::DeleteValue {
            key: format!(r"{CLASSES_KEY}\{ext}\OpenWithProgids"),
            name: PROG_ID.to_string(),
        });
    }
    ops
}

/// Register the file association for the current executable.
/// On non-Windows platforms this only reports that it is unsupported.
pub fn register() -> std::io::Result<()> {
    imp::register()
}

/// Remove everything [`register`] wrote. Same platform note as above.
pub fn unregister() -> std::io::Result<()> {
    imp::unregister()
}

/// The ProgId Windows currently has as the per-user default for ".md",
/// read from `UserChoice` (read-only; `None` on non-Windows or when no
/// default has been chosen).
pub fn current_default_progid() -> Option<String> {
    imp::current_default_progid(".md")
}

#[cfg(windows)]
mod imp {
    use super::{register_plan, unregister_plan, RegOp, PROG_ID};
    use std::io;
    use winreg::enums::{HKEY_CURRENT_USER, KEY_WRITE};
    use winreg::RegKey;

    // SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, NULL, NULL) tells
    // Explorer / Settings that associations changed, without a reboot.
    const SHCNE_ASSOCCHANGED: i32 = 0x0800_0000;
    const SHCNF_IDLIST: u32 = 0x0000;

    #[link(name = "shell32")]
    extern "system" {
        fn SHChangeNotify(
            w_event_id: i32,
            u_flags: u32,
            dw_item1: *const std::ffi::c_void,
            dw_item2: *const std::ffi::c_void,
        );
    }

    fn notify_shell() {
        unsafe {
            SHChangeNotify(
                SHCNE_ASSOCCHANGED,
                SHCNF_IDLIST,
                std::ptr::null(),
                std::ptr::null(),
            );
        }
    }

    fn apply(ops: &[RegOp]) -> io::Result<()> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        for op in ops {
            match op {
                RegOp::SetValue { key, name, value } => {
                    let (sub, _) = hkcu.create_subkey(key)?;
                    sub.set_value(name.as_deref().unwrap_or(""), &value.as_str())?;
                }
                RegOp::DeleteValue { key, name } => match hkcu.open_subkey_with_flags(key, KEY_WRITE) {
                    Ok(sub) => match sub.delete_value(name) {
                        Ok(()) => {}
                        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                        Err(e) => return Err(e),
                    },
                    Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                    Err(e) => return Err(e),
                },
                RegOp::DeleteKey { key } => match hkcu.delete_subkey_all(key) {
                    Ok(()) => {}
                    Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                    Err(e) => return Err(e),
                },
            }
        }
        Ok(())
    }

    pub fn register() -> io::Result<()> {
        let exe = std::env::current_exe()?;
        apply(&register_plan(&exe))?;
        notify_shell();
        println!(
            "Alt-md のファイル関連付けを登録しました（exe: {}）。",
            exe.display()
        );
        match current_default_progid(".md") {
            Some(p) if p == PROG_ID => {
                println!(".md の既定のアプリは Alt-md（{PROG_ID}）です。");
            }
            Some(p) => {
                println!(
                    ".md の現在の既定 ProgId は {p} です。既定を Alt-md にするには、\
                     Windows の「設定 > アプリ > 既定のアプリ」で .md を選び直してください\
                     （既定の選択は Windows の保護対象のため、アプリからは変更できません）。"
                );
            }
            None => {
                println!(
                    ".md の既定のアプリはまだ選ばれていません。\
                     Windows の「設定 > アプリ > 既定のアプリ」で Alt-md を選んでください。"
                );
            }
        }
        Ok(())
    }

    pub fn unregister() -> io::Result<()> {
        apply(&unregister_plan())?;
        notify_shell();
        println!("Alt-md のファイル関連付けを解除しました。");
        Ok(())
    }

    pub fn current_default_progid(ext: &str) -> Option<String> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let path = format!(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\{ext}\UserChoice"
        );
        hkcu.open_subkey(&path).ok()?.get_value("ProgId").ok()
    }
}

#[cfg(not(windows))]
mod imp {
    use std::io;

    pub fn register() -> io::Result<()> {
        println!("ファイル関連付けの登録は Windows 専用の機能です（この OS では未対応です）。");
        Ok(())
    }

    pub fn unregister() -> io::Result<()> {
        println!("ファイル関連付けの解除は Windows 専用の機能です（この OS では未対応です）。");
        Ok(())
    }

    pub fn current_default_progid(_ext: &str) -> Option<String> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn sample_exe() -> &'static Path {
        Path::new(r"C:\Users\test\AppData\Local\Alt-md\Alt-md.exe")
    }

    #[test]
    fn command_and_icon_value_formats() {
        assert_eq!(
            open_command(sample_exe()),
            r#""C:\Users\test\AppData\Local\Alt-md\Alt-md.exe" "%1""#
        );
        assert_eq!(
            icon_value(sample_exe()),
            r#""C:\Users\test\AppData\Local\Alt-md\Alt-md.exe",0"#
        );
    }

    #[test]
    fn register_plan_covers_all_required_entries() {
        let ops = register_plan(sample_exe());
        let has = |key: &str, name: Option<&str>, value: &str| {
            ops.contains(&RegOp::SetValue {
                key: key.to_string(),
                name: name.map(str::to_string),
                value: value.to_string(),
            })
        };
        // ProgID: description, icon, open command.
        assert!(has(r"Software\Classes\Alt-md.md", None, PROG_ID_DESCRIPTION));
        assert!(has(
            r"Software\Classes\Alt-md.md\DefaultIcon",
            None,
            &icon_value(sample_exe())
        ));
        assert!(has(
            r"Software\Classes\Alt-md.md\shell\open\command",
            None,
            &open_command(sample_exe())
        ));
        for ext in EXTENSIONS {
            // Open-with candidates and SupportedTypes.
            assert!(has(
                &format!(r"Software\Classes\{ext}\OpenWithProgids"),
                Some(PROG_ID),
                ""
            ));
            assert!(has(
                r"Software\Classes\Applications\Alt-md.exe\SupportedTypes",
                Some(ext),
                ""
            ));
            // Capabilities FileAssociations.
            assert!(has(
                r"Software\Alt-md\Capabilities\FileAssociations",
                Some(ext),
                PROG_ID
            ));
        }
        // Capabilities identity + RegisteredApplications.
        assert!(has(r"Software\Alt-md\Capabilities", Some("ApplicationName"), APP_NAME));
        assert!(has(
            r"Software\Alt-md\Capabilities",
            Some("ApplicationDescription"),
            APP_DESCRIPTION
        ));
        assert!(has(
            r"Software\RegisteredApplications",
            Some(APP_NAME),
            r"Software\Alt-md\Capabilities"
        ));
        // The plan must never write UserChoice (Windows-protected, read-only for us).
        for op in &ops {
            if let RegOp::SetValue { key, .. } = op {
                assert!(!key.contains("UserChoice"), "plan writes UserChoice: {key}");
            }
        }
    }

    #[test]
    fn unregister_plan_removes_only_our_own_entries() {
        let ops = unregister_plan();
        // Whole-subtree deletes are limited to keys Alt-md owns.
        for key in [
            r"Software\Classes\Alt-md.md",
            r"Software\Classes\Applications\Alt-md.exe",
            r"Software\Alt-md",
        ] {
            assert!(
                ops.contains(&RegOp::DeleteKey { key: key.to_string() }),
                "missing DeleteKey for {key}"
            );
        }
        // Shared keys lose only our values; their keys themselves survive.
        assert!(ops.contains(&RegOp::DeleteValue {
            key: r"Software\RegisteredApplications".to_string(),
            name: APP_NAME.to_string(),
        }));
        for ext in EXTENSIONS {
            assert!(ops.contains(&RegOp::DeleteValue {
                key: format!(r"Software\Classes\{ext}\OpenWithProgids"),
                name: PROG_ID.to_string(),
            }));
        }
        for op in &ops {
            if let RegOp::DeleteKey { key } = op {
                assert!(
                    !key.contains("OpenWithProgids") && !key.contains("RegisteredApplications"),
                    "unregister deletes a shared key: {key}"
                );
            }
        }
    }
}
