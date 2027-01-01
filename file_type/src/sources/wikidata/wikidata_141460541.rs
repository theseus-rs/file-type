use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141460541: FileType = FileType {
    file_format: &FileFormat {
        id: 141_460_541,
        source_type: SourceType::Wikidata,
        name: "Tekla PowerFab compressed package file format",
        extensions: &["tczip"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
