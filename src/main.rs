use clap::Parser;
use std::{
    path::{Path, PathBuf},
    process::ExitCode,
};

#[derive(Debug, Parser)]
#[command(name = "batch-webp", version, about = "Convert one or more WebP images to PNG")]
struct Args {
    /// WebP files or wildcard patterns (quote wildcard patterns on Windows).
    #[arg(required = true, value_name = "INPUT")]
    inputs: Vec<String>,

    /// Write PNG files to this directory instead of beside each input.
    #[arg(short, long, value_name = "DIR")]
    output_dir: Option<PathBuf>,

    /// Replace existing PNG files.
    #[arg(short, long)]
    force: bool,
}

fn expand_inputs(inputs: &[String]) -> Result<Vec<PathBuf>, String> {
    let mut paths = Vec::new();
    for input in inputs {
        if has_wildcards(input) {
            let matches = glob::glob(input)
                .map_err(|e| format!("Invalid pattern '{input}': {e}"))?;
            for entry in matches {
                paths.push(entry.map_err(|e| format!("Could not read match: {e}"))?);
            }
        } else {
            paths.push(PathBuf::from(input));
        }
    }
    paths.sort();
    paths.dedup();
    if paths.is_empty() {
        return Err("No input files matched.".into());
    }
    Ok(paths)
}

fn has_wildcards(value: &str) -> bool {
    value.contains('*') || value.contains('?') || value.contains('[')
}

fn output_path(input: &Path, output_dir: Option<&Path>) -> Result<PathBuf, String> {
    let file_name = input
        .file_stem()
        .ok_or_else(|| format!("Invalid input filename: {}", input.display()))?;
    let mut name = file_name.to_os_string();
    name.push(".png");
    Ok(match output_dir {
        Some(dir) => dir.join(name),
        None => input.with_file_name(name),
    })
}

fn convert(input: &Path, output: &Path, force: bool) -> Result<(), String> {
    if !input.is_file() {
        return Err(format!("Input file does not exist: {}", input.display()));
    }
    if input
        .extension()
        .and_then(|e| e.to_str())
        .is_none_or(|e| !e.eq_ignore_ascii_case("webp"))
    {
        return Err(format!("Not a WebP file: {}", input.display()));
    }
    if output.exists() && !force {
        return Err(format!(
            "Output already exists (use --force to replace): {}",
            output.display()
        ));
    }

    let image =
        image::open(input).map_err(|e| format!("Could not decode {}: {e}", input.display()))?;
    image
        .save_with_format(output, image::ImageFormat::Png)
        .map_err(|e| format!("Could not write {}: {e}", output.display()))
}

fn run(args: Args) -> Result<(), i32> {
    let inputs = expand_inputs(&args.inputs).map_err(|e| {
        eprintln!("Error: {e}");
        2
    })?;

    if let Some(dir) = &args.output_dir {
        std::fs::create_dir_all(dir).map_err(|e| {
            eprintln!("Could not create output directory {}: {e}", dir.display());
            2
        })?;
    }

    let mut failures = 0;
    for input in &inputs {
        let output = match output_path(input, args.output_dir.as_deref()) {
            Ok(path) => path,
            Err(error) => {
                eprintln!("✗ {error}");
                failures += 1;
                continue;
            }
        };
        match convert(input, &output, args.force) {
            Ok(()) => println!("✓ {} -> {}", input.display(), output.display()),
            Err(error) => {
                eprintln!("✗ {error}");
                failures += 1;
            }
        }
    }

    println!(
        "Processed {} file(s): {} succeeded, {} failed.",
        inputs.len(),
        inputs.len() - failures,
        failures
    );
    if failures == 0 {
        Ok(())
    } else {
        Err(1)
    }
}

fn main() -> ExitCode {
    match run(Args::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(code) => ExitCode::from(code as u8),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgba};

    fn webp_fixture(path: &Path) {
        let image: ImageBuffer<Rgba<u8>, Vec<u8>> =
            ImageBuffer::from_pixel(2, 2, Rgba([20, 40, 60, 255]));
        image
            .save_with_format(path, image::ImageFormat::WebP)
            .unwrap();
    }

    #[test]
    fn converts_webp_to_png_and_preserves_pixels() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("sample.webp");
        let output = dir.path().join("sample.png");
        webp_fixture(&input);
        convert(&input, &output, false).unwrap();
        let decoded = image::open(output).unwrap().to_rgba8();
        assert_eq!(decoded.get_pixel(0, 0).0, [20, 40, 60, 255]);
    }

    #[test]
    fn refuses_to_overwrite_without_force() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("sample.webp");
        let output = dir.path().join("sample.png");
        webp_fixture(&input);
        std::fs::write(&output, b"keep me").unwrap();
        assert!(convert(&input, &output, false).is_err());
        assert_eq!(std::fs::read(output).unwrap(), b"keep me");
    }

    #[test]
    fn force_replaces_existing_output() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("sample.webp");
        let output = dir.path().join("sample.png");
        webp_fixture(&input);
        std::fs::write(&output, b"old").unwrap();
        convert(&input, &output, true).unwrap();
        assert!(image::open(output).is_ok());
    }

    #[test]
    fn wildcard_detection() {
        assert!(has_wildcards("photos/*.webp"));
        assert!(has_wildcards("image?.webp"));
        assert!(!has_wildcards("my photos/image.webp"));
    }

    #[test]
    fn output_directory_keeps_stem() {
        let path = output_path(
            Path::new("folder/my photo.WEBP"),
            Some(Path::new("out")),
        )
        .unwrap();
        assert_eq!(path, PathBuf::from("out/my photo.png"));
    }
}
