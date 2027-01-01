use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141345899: FileType = FileType {
    file_format: &FileFormat {
        id: 141_345_899,
        source_type: SourceType::Wikidata,
        name: "CADSoftTools Drawing Template",
        extensions: &["dxt"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
