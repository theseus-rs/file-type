use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_4064453545: FileType = FileType {
    file_format: &FileFormat {
        id: 4_064_453_545,
        source_type: SourceType::Iana,
        name: "prs.ktb+zip",
        extensions: &[],
        media_types: &["application/prs.ktb+zip"],
        signatures: &[],
        related_formats: &[],
    },
};
