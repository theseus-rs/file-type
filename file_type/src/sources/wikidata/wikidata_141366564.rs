use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141366564: FileType = FileType {
    file_format: &FileFormat {
        id: 141_366_564,
        source_type: SourceType::Wikidata,
        name: "Autodesk Shape Manager Text File",
        extensions: &["smt"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
