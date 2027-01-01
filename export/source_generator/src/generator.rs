use crate::{Source, generate_maps};
use file_type::FileType;
use file_type::format::FileFormat;
use file_type::sources;
use std::collections::BTreeSet;
use std::path::Path;
use std::{fs, io};
use tracing::{info, warn};

/// Generate Rust source files for the supplied file formats.
///
/// # Errors
/// Returns an error when no file formats are supplied or generated output cannot be read, removed,
/// or written.
pub fn generate(file_formats: &[FileFormat], source_dir: &Path, dry_run: bool) -> io::Result<()> {
    let Some(first_file_format) = file_formats.first() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "No file formats",
        ));
    };
    let source = format!("{:?}", first_file_format.source_type).to_lowercase();
    remove_stale_source_files(file_formats, source_dir, &source, dry_run)?;

    // Generate the module file
    let mut module_code = vec!["use crate::FileType;".to_string(), String::new()];
    for file_format in file_formats {
        let name = format!("{source}_{}", file_format.id);
        module_code.push(format!("pub(crate) mod {name};"));
    }
    module_code.push(String::new());
    for file_format in file_formats {
        let name = format!("{source}_{}", file_format.id);
        module_code.push(format!("pub(crate) use {name}::{};", name.to_uppercase()));
    }
    module_code.push(String::new());
    module_code.push("#[doc(hidden)]".to_string());
    module_code.push("pub const FILE_TYPES: &[&FileType] = &[".to_string());
    for file_format in file_formats {
        let name = format!("{source}_{}", file_format.id);
        module_code.push(format!("    &{},", name.to_uppercase()));
    }
    module_code.push("];".to_string());
    module_code.push(String::new());
    write_source(
        &source_dir.with_extension("rs"),
        &module_code.join("\n"),
        dry_run,
    )?;

    // Generate source files for each file format
    for file_format in file_formats {
        let mut structs = vec!["FileFormat", "SourceType"];
        if !file_format.signatures.is_empty() {
            structs.extend_from_slice(&[
                "ByteSequence",
                "PositionType",
                "Regex",
                "Signature",
                "Token",
            ]);
        }
        if !file_format.related_formats.is_empty() {
            structs.extend_from_slice(&["RelatedFormat", "RelationshipType"]);
        }
        structs.sort_unstable();
        let name = format!("{source}_{}", file_format.id);
        let source_code = [
            format!(
                "use crate::format::{{{structs}}};",
                structs = structs.join(", ")
            ),
            "use crate::FileType;".to_string(),
            String::new(),
            format!(
                "pub(crate) const {}: FileType = FileType {{ file_format: &{} }};",
                name.to_uppercase(),
                file_format.to_source(),
            ),
        ]
        .join("\n");

        let file_name = source_dir.join(format!("{name}.rs"));
        write_source(&file_name, &source_code, dry_run)?;
    }
    let Some(map_source_dir) = source_dir.parent().and_then(Path::parent) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Invalid source directory: {}", source_dir.display()),
        ));
    };
    let source_type = &first_file_format.source_type;
    let mut all_file_formats = sources::file_types()
        .map(FileType::file_format)
        .filter(|file_format| &file_format.source_type != source_type)
        .collect::<Vec<&FileFormat>>();
    all_file_formats.extend(file_formats.iter());
    all_file_formats.sort();
    generate_maps(&all_file_formats, map_source_dir, dry_run)
}

pub(crate) fn write_source(path: &Path, source: &str, dry_run: bool) -> io::Result<()> {
    if dry_run {
        warn!("[dry-run] Writing {}", path.display());
        return Ok(());
    }
    info!("Writing {}", path.display());
    fs::write(path, source)
}

fn remove_stale_source_files(
    file_formats: &[FileFormat],
    source_dir: &Path,
    source: &str,
    dry_run: bool,
) -> io::Result<()> {
    let expected_files = file_formats
        .iter()
        .map(|file_format| format!("{source}_{}.rs", file_format.id))
        .collect::<BTreeSet<String>>();
    let prefix = format!("{source}_");

    fs::read_dir(source_dir)?
        .try_for_each(|entry| remove_stale_file(entry, &prefix, &expected_files, dry_run))
}

fn remove_stale_file(
    entry: io::Result<fs::DirEntry>,
    prefix: &str,
    expected_files: &BTreeSet<String>,
    dry_run: bool,
) -> io::Result<()> {
    let path = entry?.path();
    let file_name = path.file_name().and_then(|name| name.to_str());
    if !file_name.is_some_and(|name| name.starts_with(prefix) && !expected_files.contains(name))
        || !path.is_file()
        || !path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("rs"))
    {
        return Ok(());
    }

    if dry_run {
        warn!("[dry-run] Removing {}", path.display());
        return Ok(());
    }
    info!("Removing {}", path.display());
    fs::remove_file(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generate_maps;
    use file_type::format::{RelatedFormat, RelationshipType, Signature, SourceType};
    use std::env;
    use tracing_subscriber::util::SubscriberInitExt;

    fn trace_generation() -> tracing::subscriber::DefaultGuard {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::INFO)
            .with_writer(io::sink)
            .set_default()
    }

    #[test]
    fn test_generate_errors() {
        let failed_entry = Err(io::Error::from(io::ErrorKind::PermissionDenied));
        assert_eq!(
            remove_stale_file(failed_entry, "default_", &BTreeSet::new(), false)
                .unwrap_err()
                .kind(),
            io::ErrorKind::PermissionDenied
        );
        let dir = Path::new(".");
        assert_eq!(
            generate(&[], dir, true).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        assert_eq!(
            generate_maps(&[], dir, true).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );

        let file_format = FileFormat::default();
        assert_eq!(
            generate(&[file_format], dir, true).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
    }

    #[test]
    fn test_generate_propagates_output_errors() {
        let _guard = trace_generation();
        let root = env::temp_dir().join(format!("file-type-write-errors-{}", std::process::id()));
        let dir = root.join("sources").join("default");
        let formats = [FileFormat::default()];
        assert_eq!(
            generate(&formats, &dir, false).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        fs::create_dir_all(&dir).unwrap();

        // A directory in place of each output file forces a write error on every platform.
        for path in [
            dir.with_extension("rs"),
            dir.join("default_0.rs"),
            root.join("signatures.rs"),
            root.join("extensions.rs"),
            root.join("media_types.rs"),
        ] {
            fs::create_dir_all(&path).unwrap();
            assert!(
                generate(&formats, &dir, false).is_err(),
                "{}",
                path.display()
            );
            fs::remove_dir(&path).unwrap();
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn test_sparse_registry_imports() {
        let root = env::temp_dir().join(format!("file-type-sparse-{}", std::process::id()));
        let dir = root.join("sources").join("wikidata");
        fs::create_dir_all(&dir).unwrap();
        let format = FileFormat {
            id: 42,
            source_type: SourceType::Wikidata,
            extensions: &["example"],
            ..Default::default()
        };
        generate(&[format], &dir, false).unwrap();

        let extensions = fs::read_to_string(root.join("extensions.rs")).unwrap();
        assert!(
            extensions.contains("#[cfg(feature = \"wikidata\")]\nuse crate::sources::wikidata;")
        );
        assert!(extensions.contains("&wikidata::WIKIDATA_42"));
        for name in ["signatures.rs", "media_types.rs"] {
            let map = fs::read_to_string(root.join(name)).unwrap();
            assert!(!map.contains("use crate::sources::wikidata;"), "{name}");
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn test_generate_writes_sources_and_removes_stale_files() {
        let _guard = trace_generation();
        let root = env::temp_dir().join(format!(
            "file-type-source-generator-test-{}",
            std::process::id()
        ));
        let source_dir = root.join("src").join("sources").join("default");
        assert!(fs::create_dir_all(&source_dir).is_ok());

        let stale_file = source_dir.join("default_999.rs");
        assert!(fs::write(&stale_file, "stale").is_ok());
        let other_file = source_dir.join("other_999.rs");
        fs::write(&other_file, "unrelated").unwrap();
        let file_format = FileFormat {
            id: 42,
            source_type: SourceType::Default,
            name: "Test format",
            signatures: &[Signature {
                byte_sequences: &[],
            }],
            related_formats: &[RelatedFormat {
                relationship_type: RelationshipType::HasPriorityOver,
                id: 1,
            }],
            ..Default::default()
        };

        generate(std::slice::from_ref(&file_format), &source_dir, true).unwrap();
        assert!(stale_file.exists());
        assert!(!source_dir.with_extension("rs").exists());
        assert!(generate(&[file_format], &source_dir, false).is_ok());
        assert!(!stale_file.exists());
        assert_eq!(fs::read_to_string(other_file).unwrap(), "unrelated");
        assert!(source_dir.with_extension("rs").exists());
        let source = fs::read_to_string(source_dir.join("default_42.rs")).unwrap();
        assert!(source.contains("RelatedFormat, RelationshipType"));
        assert!(source.contains("RelationshipType::HasPriorityOver, id: 1"));
        assert!(root.join("src").join("signatures.rs").exists());
        assert!(root.join("src").join("extensions.rs").exists());
        assert!(root.join("src").join("media_types.rs").exists());
        assert!(fs::remove_dir_all(root).is_ok());
    }
}
