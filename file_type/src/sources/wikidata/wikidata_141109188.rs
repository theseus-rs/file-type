use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141109188: FileType = FileType {
    file_format: &FileFormat {
        id: 141_109_188,
        source_type: SourceType::Wikidata,
        name: "Q141109188",
        extensions: &["character.txt"],
        media_types: &["text/plain"],
        signatures: &[],
        related_formats: &[],
    },
};
