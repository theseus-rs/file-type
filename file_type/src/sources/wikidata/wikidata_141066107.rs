use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141066107: FileType = FileType {
    file_format: &FileFormat {
        id: 141_066_107,
        source_type: SourceType::Wikidata,
        name: "Ant Movie Catalog file format",
        extensions: &["amc"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
