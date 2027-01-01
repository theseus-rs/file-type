use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_1274191: FileType = FileType {
    file_format: &FileFormat {
        id: 1_274_191,
        source_type: SourceType::Wikidata,
        name: "INTERLIS",
        extensions: &["ili", "itf", "xtf"],
        media_types: &["text/plain", "text/xml"],
        signatures: &[],
        related_formats: &[],
    },
};
