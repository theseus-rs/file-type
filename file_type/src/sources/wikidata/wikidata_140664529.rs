use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_140664529: FileType = FileType {
    file_format: &FileFormat {
        id: 140_664_529,
        source_type: SourceType::Wikidata,
        name: "GGML Universal File (GGUF) 1",
        extensions: &["gguf"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
