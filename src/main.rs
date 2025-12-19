use std::env;
use std::fs;
use std::path::Path;

#[cfg(windows)]
use clipboard_win::{formats, set_clipboard, SysResult};

#[cfg(windows)]
fn set_files_to_clipboard(file_paths: &[String]) -> SysResult<()> {
    set_clipboard(formats::FileList, file_paths)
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
                    Some(abs_str) => absolute_paths.push(abs_str.to_string()),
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
