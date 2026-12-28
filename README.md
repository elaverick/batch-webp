# batch-webp

A small Windows command-line tool for batch-converting WebP images to PNG.

## Usage

Pass one or more files, quote paths containing spaces, or use wildcard patterns:

```powershell
# Several files
batch-webp.exe photo.webp icon.webp "C:\Users\me\My Pictures\banner.webp"

# Wildcards (quote the pattern so the program, not the shell, expands it)
batch-webp.exe "*.webp"
batch-webp.exe "C:\Users\me\My Pictures\*.webp"

# Mix individual files and patterns
batch-webp.exe "*.webp" "archive\*.webp" "My image.webp"

# Put all output files in another directory
batch-webp.exe -o converted "*.webp"

# Replace existing PNG files
batch-webp.exe --force "*.webp"
```

Output PNGs are written beside their source files by default. The original WebP files are never modified. Existing PNG files are skipped with an error unless `--force` is supplied. The command processes every matched input and returns a non-zero exit code if any conversion fails.

### Wildcards on Windows

Quote wildcard arguments (for example, `"*.webp"`) so PowerShell or Command Prompt passes the pattern to the program. This tool expands `*`, `?`, and character-class patterns itself. Paths containing spaces should be enclosed in quotes.

## Build from source

Requires the stable Rust toolchain:

```powershell
cargo build --release
cargo test
```

## License

MIT
