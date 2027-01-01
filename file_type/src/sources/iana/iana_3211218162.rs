use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_3211218162: FileType = FileType {
    file_format: &FileFormat {
        id: 3_211_218_162,
        source_type: SourceType::Iana,
        name: "vnd.evdelion.utlagg+json",
        extensions: &[],
        media_types: &["application/vnd.evdelion.utlagg+json"],
        signatures: &[],
        related_formats: &[],
    },
};
