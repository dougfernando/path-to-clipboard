use clipboard_win::{Clipboard, formats, Setter, SysResult};
use std::env;

fn set_files_to_clipboard(file_paths: &[String]) -> SysResult<()> {
    let _clip = Clipboard::new_attempts(10)?;
    formats::FileList.write_clipboard(file_paths)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file_path>", args[0]);
        return;
    }
    
    let paths = &args[1..];
    
    match set_files_to_clipboard(paths) {
        Ok(_) => println!("File(s) copied to clipboard: {:?}", paths),
        Err(e) => eprintln!("Failed to copy file(s) to clipboard: {}", e),
    }
}
