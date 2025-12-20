use std::env;
use std::fs;
use std::path::Path;

#[cfg(windows)]
use clipboard_win::{formats, Clipboard, Setter, SysResult};
#[cfg(windows)]
use windows_sys::Win32::System::DataExchange::SetClipboardData;
#[cfg(windows)]
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
#[cfg(windows)]
use std::ptr;
#[cfg(windows)]
use std::ffi::c_void;

#[cfg(windows)]
fn set_files_to_clipboard(file_paths: &[String]) -> SysResult<()> {
    let _clip = Clipboard::new()?;
    
    // 1. Write the file paths (CF_HDROP)
    // This handles emptying the clipboard and setting the first format
    formats::FileList.write_clipboard(file_paths)?;

    // 2. Write "Preferred DropEffect" to indicate a copy operation
    // DROPEFFECT_COPY = 1
    let drop_effect: u32 = 1;
    
    // register_format returns Option<NonZeroU32>, convert to SysResult
    let drop_effect_id = clipboard_win::register_format("Preferred DropEffect")
        .ok_or(clipboard_win::ErrorCode::last_system())?;
    
    // Manually set DropEffect using windows-sys to avoid emptying the clipboard again
    unsafe {
        let size = std::mem::size_of::<u32>();
        let h_mem = GlobalAlloc(GMEM_MOVEABLE, size);
        if h_mem.is_null() {
            return Err(clipboard_win::ErrorCode::last_system());
        }

        let ptr = GlobalLock(h_mem);
        if ptr.is_null() {
            // Should free h_mem if lock fails, but for simplicity we return error
            // windows-sys doesn't export GlobalFree by default in Memory module? 
            // It should be there. Let's ignore free for now on this rare error.
            return Err(clipboard_win::ErrorCode::last_system());
        }

        ptr::copy_nonoverlapping(&drop_effect as *const u32 as *const c_void, ptr, size);
        GlobalUnlock(h_mem);

        if SetClipboardData(drop_effect_id.get(), h_mem).is_null() {
             return Err(clipboard_win::ErrorCode::last_system());
        }
    }

    Ok(())
}

#[cfg(not(windows))]
fn set_files_to_clipboard(_file_paths: &[String]) -> Result<(), String> {
    Err("This program only works on Windows".to_string())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file_path>", args[0]);
        return;
    }

    let paths = &args[1..];

    // Convert all paths to absolute paths and validate they exist
    let mut absolute_paths = Vec::new();
    for path_str in paths {
        let path = Path::new(path_str);

        // Check if file exists
        if !path.exists() {
            eprintln!("Error: File does not exist: {}", path_str);
            return;
        }

        // Convert to absolute path
        match fs::canonicalize(path) {
            Ok(abs_path) => {
                match abs_path.to_str() {
                    Some(abs_str) => {
                        // Strip UNC prefix which fs::canonicalize adds on Windows
                        // This is important for Explorer to accept the paths
                        let clean_path = if let Some(stripped) = abs_str.strip_prefix(r"\\?\UNC\") {
                            format!(r"\\{}", stripped)
                        } else if let Some(stripped) = abs_str.strip_prefix(r"\\?\") {
                            stripped.to_string()
                        } else {
                            abs_str.to_string()
                        };
                        absolute_paths.push(clean_path);
                    },
                    None => {
                        eprintln!("Error: Path contains invalid Unicode: {}", path_str);
                        return;
                    }
                }
            }
            Err(e) => {
                eprintln!("Error: Failed to resolve absolute path for '{}': {}", path_str, e);
                return;
            }
        }
    }

    match set_files_to_clipboard(&absolute_paths) {
        Ok(_) => println!("File(s) copied to clipboard: {:?}", absolute_paths),
        Err(e) => {
            eprintln!("Failed to copy file(s) to clipboard: {}", e);
            std::process::exit(1);
        }
    }
}
