use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141109107: FileType = FileType {
    file_format: &FileFormat {
        id: 141_109_107,
        source_type: SourceType::Wikidata,
        name: "UTAU Sequence Text",
        extensions: &["ust"],
        media_types: &["text/plain"],
        signatures: &[],
        related_formats: &[],
    },
};
