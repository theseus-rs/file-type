use crate::generator::write_source;
use file_type::format::{FileFormat, Signature, SourceType};
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;

const SIGNATURE_LINTS: &str = r#"#![allow(
    clippy::decimal_literal_representation,
    reason = "phf_codegen emits decimal keys, but only some signatures trigger this lint"
)]"#;
const MAP_LINTS: &str =
    r#"#[expect(clippy::unreadable_literal, reason = "phf_codegen emits ungrouped integers")]"#;

/// Generate the lookup maps used by the `file_type` crate.
///
/// # Errors
/// Returns an error when no file formats are supplied or an output file cannot be written.
pub fn generate_maps(
    file_formats: &[&FileFormat],
    source_dir: &Path,
    dry_run: bool,
) -> io::Result<()> {
    if file_formats.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "No file formats",
        ));
    }

    generate_signatures_map(file_formats, source_dir, dry_run)?;
    generate_extension_map(file_formats, source_dir, dry_run)?;
    generate_media_types_map(file_formats, source_dir, dry_run)
}

fn generate_signatures_map(
    file_formats: &[&FileFormat],
    source_dir: &Path,
    dry_run: bool,
) -> io::Result<()> {
    let mut signatures = BTreeMap::new();
    for file_format in file_formats {
        for key in file_format.signatures.iter().map(Signature::key) {
            let references: &mut Vec<&FileFormat> = signatures.entry(key).or_default();
            references.push(file_format);
            references.sort();
        }
    }

    let imports = imports_source(&signatures);
    let mut map = phf_codegen::Map::new();
    for (signature, matches) in signatures {
        let references = references_source(&matches);
        map.entry(signature, references);
    }

    let source = format!(
        "{SIGNATURE_LINTS}\n\n{imports}\n\n{MAP_LINTS}\npub(crate) static MAP: phf::Map<u64, &'static [&'static FileType]> = {};\n",
        map.build()
    );
    write_source(&source_dir.join("signatures.rs"), &source, dry_run)
}

fn generate_extension_map(
    file_formats: &[&FileFormat],
    source_dir: &Path,
    dry_run: bool,
) -> io::Result<()> {
    let mut extensions = BTreeMap::new();
    for file_format in file_formats {
        for extension in file_format.extensions {
            let references: &mut Vec<&FileFormat> = extensions.entry(*extension).or_default();
            references.push(file_format);
            references.sort();
        }
    }

    let imports = imports_source(&extensions);
    let mut map = phf_codegen::Map::new();
    for (extension, matches) in extensions {
        let references = references_source(&matches);
        map.entry(extension, references);
    }

    let source = format!(
        "{imports}\n\n{MAP_LINTS}\npub(crate) static MAP: phf::Map<&'static str, &'static [&'static FileType]> = {};\n",
        map.build()
    );
    write_source(&source_dir.join("extensions.rs"), &source, dry_run)
}

fn generate_media_types_map(
    file_formats: &[&FileFormat],
    source_dir: &Path,
    dry_run: bool,
) -> io::Result<()> {
    let mut media_types = BTreeMap::new();
    for file_format in file_formats {
        for media_type in file_format.media_types {
            let references: &mut Vec<&FileFormat> = media_types.entry(*media_type).or_default();
            references.push(file_format);
            references.sort();
        }
    }

    let imports = imports_source(&media_types);
    let mut map = phf_codegen::Map::new();
    for (media_type, matches) in media_types {
        let references = references_source(&matches);
        map.entry(media_type, references);
    }

    let source = format!(
        "{imports}\n\n{MAP_LINTS}\npub(crate) static MAP: phf::Map<&'static str, &'static [&'static FileType]> = {};\n",
        map.build()
    );
    write_source(&source_dir.join("media_types.rs"), &source, dry_run)
}

fn imports_source<K>(entries: &BTreeMap<K, Vec<&FileFormat>>) -> String {
    let mut sources = entries
        .values()
        .flatten()
        .map(|format| &format.source_type)
        .collect::<BTreeSet<_>>();
    let mut imports = vec!["use crate::FileType;".to_string()];
    if sources.remove(&SourceType::Default) {
        imports.push("use crate::sources::default;".to_string());
    }

    // SourceType sorts by detection priority. Keep imports in module name order.
    let mut modules = sources
        .into_iter()
        .map(|source| format!("{source:?}").to_lowercase())
        .collect::<Vec<_>>();
    modules.sort_unstable();
    for module in modules {
        imports.push(format!("#[cfg(feature = \"{module}\")]"));
        imports.push(format!("use crate::sources::{module};"));
    }
    imports.join("\n")
}

fn references_source(file_formats: &[&FileFormat]) -> String {
    let references = file_formats
        .iter()
        .map(|file_format| file_format_reference(file_format))
        .collect::<Vec<String>>();
    format!("&[{}]", references.join(","))
}

fn file_format_reference(file_format: &FileFormat) -> String {
    let source = format!("{:?}", file_format.source_type).to_lowercase();
    let id = file_format.id;
    let constant = format!("{}_{id}", source.to_uppercase());
    let reference = format!("&{source}::{constant}");

    if matches!(file_format.source_type, SourceType::Default) {
        reference
    } else {
        format!("\n#[cfg(feature = \"{source}\")]\n{reference}")
    }
}
