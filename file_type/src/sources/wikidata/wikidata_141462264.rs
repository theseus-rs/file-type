use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141462264: FileType = FileType {
    file_format: &FileFormat {
        id: 141_462_264,
        source_type: SourceType::Wikidata,
        name: "Tekla Structures Designer file format",
        extensions: &["tsmd"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
