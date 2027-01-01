use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141366504: FileType = FileType {
    file_format: &FileFormat {
        id: 141_366_504,
        source_type: SourceType::Wikidata,
        name: "Autodesk Inventor Stress Analysis FSAT Data file",
        extensions: &["fsat"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
