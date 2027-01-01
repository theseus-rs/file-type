use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141109182: FileType = FileType {
    file_format: &FileFormat {
        id: 141_109_182,
        source_type: SourceType::Wikidata,
        name: "frequency analysis file",
        extensions: &["frq"],
        media_types: &["application/octet-stream"],
        signatures: &[],
        related_formats: &[],
    },
};
