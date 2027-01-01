use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141475212: FileType = FileType {
    file_format: &FileFormat {
        id: 141_475_212,
        source_type: SourceType::Wikidata,
        name: "Trimble Field Link file format",
        extensions: &["tfl"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
