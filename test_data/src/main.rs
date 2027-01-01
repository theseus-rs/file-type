//! This crate generates test files based on the source signatures.

#![forbid(unsafe_code)]

use file_type::format::SourceType;
use file_type::sources::wikidata;
use std::io;

mod generator;
mod supported_formats;
mod test_signature;

fn main() -> io::Result<()> {
    supported_formats::generate()?;
    generator::generate(&SourceType::Wikidata, wikidata::FILE_TYPES)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_main() -> io::Result<()> {
        main()
    }
}
