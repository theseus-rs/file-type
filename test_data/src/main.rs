//! This crate generates test files based on the source signatures.

#![forbid(unsafe_code)]

use file_type::format::SourceType;
use file_type::sources::wikidata;
use std::io;
use std::path::Path;

mod generator;
mod supported_formats;
mod test_signature;

fn main() -> io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    generate(&root.join("..").join("FILETYPES.md"))
}

fn generate(index: &Path) -> io::Result<()> {
    supported_formats::generate(index)?;
    generator::generate(&SourceType::Wikidata, wikidata::FILE_TYPES)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unwritable_index() {
        assert!(generate(Path::new(".")).is_err());
    }

    #[test]
    fn test_main() -> io::Result<()> {
        main()
    }
}
