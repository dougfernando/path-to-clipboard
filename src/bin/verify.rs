use clipboard_win::{formats, Getter, SysResult, Clipboard};
use std::convert::TryInto;

fn main() -> SysResult<()> {
    let _clip = Clipboard::new()?;

    // 1. Read files (CF_HDROP)
    let mut files: Vec<String> = Vec::new();
    match formats::FileList.read_clipboard(&mut files) {
        Ok(_) => println!("Files in clipboard: {:?}", files),
        Err(e) => println!("Error reading files: {}", e),
    }

    // 2. Read "Preferred DropEffect"
    // DROPEFFECT_COPY = 1
    // DROPEFFECT_MOVE = 2
    let drop_effect_id = clipboard_win::register_format("Preferred DropEffect")
        .ok_or(clipboard_win::ErrorCode::last_system())?;
    
    let mut bytes = Vec::new();
    match formats::RawData(drop_effect_id.get()).read_clipboard(&mut bytes) {
        Ok(_) => {
            if bytes.len() == 4 {
                let val = u32::from_ne_bytes(bytes.as_slice().try_into().unwrap());
                println!("Preferred DropEffect: {}", val);
            } else {
                println!("Preferred DropEffect raw bytes: {:?}", bytes);
            }
        },
        Err(e) => println!("Error reading Preferred DropEffect: {}", e),
    }

    Ok(())
}