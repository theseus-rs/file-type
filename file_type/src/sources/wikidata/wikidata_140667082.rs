use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_140667082: FileType = FileType {
    file_format: &FileFormat {
        id: 140_667_082,
        source_type: SourceType::Wikidata,
        name: "GGML Universal File (GGUF) 2",
        extensions: &["gguf"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
