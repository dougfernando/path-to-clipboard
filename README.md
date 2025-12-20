# Path to Clipboard

A Windows utility to copy file paths to the clipboard in a format that works with clipboard managers and email attachments.

## Problem Solved

The original version of this tool copied file paths to the clipboard, but they weren't recognized by:
- Clipboard managers
- Email clients (for attaching files)
- Other applications expecting actual file references

### Root Cause

Windows' `CF_HDROP` clipboard format (used for file lists) requires **absolute, fully-qualified paths**. The original code passed paths as-is from command-line arguments, which could be relative paths like `myfile.txt`. Applications that expect file references would validate the paths and fail, falling back to treating them as plain text.

### The Fix

The updated version:
1. **Validates file existence** - Checks that each file exists before attempting to copy
2. **Converts to absolute paths** - Uses `fs::canonicalize()` to convert all paths to fully-qualified absolute paths
3. **Strips UNC prefixes** - Removes `\\?\` prefixes that can confuse some Windows applications (like Explorer)
4. **Sets Preferred DropEffect** - Explicitly marks the clipboard content as a "Copy" operation so Windows Explorer accepts the paste action
5. **Validates Unicode** - Ensures paths can be properly represented as strings
6. **Handles errors gracefully** - Provides clear error messages for missing files or invalid paths

## Requirements

**Platform:** Windows only

This tool uses the Windows-specific clipboard API and will not work on macOS or Linux.

## Usage

```bash
path-to-clipboard <file_path> [file_path2] [file_path3] ...
```

### Examples

```bash
# Single file (relative path - will be converted to absolute)
path-to-clipboard myfile.txt

# Single file (absolute path)
path-to-clipboard C:\Users\YourName\Documents\myfile.txt

# Multiple files
path-to-clipboard file1.txt file2.txt file3.txt
```

## Building

### On Windows

```bash
cargo build --release
```

### Cross-compiling for Windows from Linux/macOS

```bash
cargo build --release --target x86_64-pc-windows-gnu
```

## How It Works

1. Takes file paths as command-line arguments
2. Validates each file exists
3. Converts each path to an absolute path using `std::fs::canonicalize()`
4. Cleans the path by removing UNC prefixes (e.g., `\\?\`) which ensures compatibility with Windows Explorer
5. Writes the absolute paths to the Windows clipboard using the `CF_HDROP` format
6. Sets the `Preferred DropEffect` clipboard format to `DROPEFFECT_COPY`
7. Applications can now recognize the clipboard content as actual file references and Explorer accepts the paste action

## Technical Details

- Uses the `clipboard-win` crate for Windows clipboard access
- Implements the `FileList` format which maps to Windows' `CF_HDROP`
- Includes retry logic (up to 10 attempts) to handle clipboard lock contention
- Absolute paths ensure files can be located regardless of working directory

## References

- [Microsoft CF_HDROP Documentation](https://learn.microsoft.com/en-us/windows/win32/shell/clipboard)
- [clipboard-win crate](https://docs.rs/clipboard-win)
