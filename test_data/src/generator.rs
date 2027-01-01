use crate::test_signature::TestSignature;
use file_type::FileType;
use file_type::format::SourceType;
use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub(crate) fn generate(source_type: &SourceType, file_types: &[&FileType]) -> io::Result<()> {
    let crate_dir = env!("CARGO_MANIFEST_DIR");
    let source_type_name = format!("{source_type:?}").to_lowercase();
    let test_data_path = PathBuf::from(crate_dir).join(&source_type_name);
    file_types
        .iter()
        .try_for_each(|file_type| generate_file_type(file_type, &test_data_path, &source_type_name))
}

#[expect(
    clippy::print_stderr,
    reason = "The fixture generator reports skipped files to the terminal"
)]
fn generate_file_type(
    file_type: &FileType,
    test_data_path: &Path,
    source_type_name: &str,
) -> io::Result<()> {
    let id = file_type.id();

    for extension in file_type.extensions() {
        // Skip if the extension contains invalid characters
        if !is_valid_extension(extension) {
            eprintln!("Invalid extension: {extension}");
            continue;
        }

        let path = test_data_path.join(format!("{source_type_name}-{id}.{extension}"));
        if File::create(&path).is_err() {
            eprintln!("Failed to create extension file: {}", path.display());
        }
    }

    let extension = match file_type.extensions().first() {
        Some(extension) if is_valid_extension(extension) => format!(".{extension}"),
        _ => String::new(),
    };

    file_type
        .file_format()
        .signatures
        .iter()
        .enumerate()
        .try_for_each(|(index, signature)| {
            let path = test_data_path.join(format!(
                "{source_type_name}-{id}-signature-{index}{extension}"
            ));
            let test_data_signature = signature.to_test_signature();
            let Ok(mut file) = File::create(&path) else {
                eprintln!("Failed to create signature file: {}", path.display());
                return Ok(());
            };
            file.write_all(&test_data_signature)
        })
}

fn is_valid_extension(extension: &str) -> bool {
    !extension.contains(|c: char| ['?', '*', ':'].contains(&c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_missing_output_directory_skips_extension_and_signature_files() {
        let directory =
            std::env::temp_dir().join(format!("file-type-missing-{}", std::process::id()));
        assert!(!directory.exists());
        let png = FileType::from_bytes(b"\x89PNG\r\n\x1A\n");
        assert_eq!(png.extensions(), ["png"]);
        assert_ne!(png.file_format().signatures, []);

        generate_file_type(png, &directory, "wikidata").unwrap();
        assert!(!directory.exists());
    }
}
