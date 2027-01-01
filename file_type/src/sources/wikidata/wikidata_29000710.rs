use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_29000710: FileType = FileType {
    file_format: &FileFormat {
        id: 29_000_710,
        source_type: SourceType::Wikidata,
        name: "Triangular Irregular Network",
        extensions: &["tin"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
