use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141960340: FileType = FileType {
    file_format: &FileFormat {
        id: 141_960_340,
        source_type: SourceType::Wikidata,
        name: "DGN v7",
        extensions: &["dgn"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
