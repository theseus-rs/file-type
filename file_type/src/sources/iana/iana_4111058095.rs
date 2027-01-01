use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_4111058095: FileType = FileType {
    file_format: &FileFormat {
        id: 4_111_058_095,
        source_type: SourceType::Iana,
        name: "vnd.deckyard.deck",
        extensions: &[],
        media_types: &["application/vnd.deckyard.deck"],
        signatures: &[],
        related_formats: &[],
    },
};
