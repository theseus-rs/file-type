use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_1545219995: FileType = FileType {
    file_format: &FileFormat {
        id: 1_545_219_995,
        source_type: SourceType::Iana,
        name: "vnd.nanorix.auditproof+json",
        extensions: &[],
        media_types: &["application/vnd.nanorix.auditproof+json"],
        signatures: &[],
        related_formats: &[],
    },
};
