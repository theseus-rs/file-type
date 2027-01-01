use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141460438: FileType = FileType {
    file_format: &FileFormat {
        id: 141_460_438,
        source_type: SourceType::Wikidata,
        name: "Tekla Collaboration file format",
        extensions: &["tczip"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
