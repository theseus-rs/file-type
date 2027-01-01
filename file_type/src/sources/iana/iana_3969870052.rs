use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_3969870052: FileType = FileType {
    file_format: &FileFormat {
        id: 3_969_870_052,
        source_type: SourceType::Iana,
        name: "vnd.jos+json",
        extensions: &[],
        media_types: &["application/vnd.jos+json"],
        signatures: &[],
        related_formats: &[],
    },
};
