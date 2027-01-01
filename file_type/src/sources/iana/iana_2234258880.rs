use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2234258880: FileType = FileType {
    file_format: &FileFormat {
        id: 2_234_258_880,
        source_type: SourceType::Iana,
        name: "vnd.jupiter.jdx+json",
        extensions: &[],
        media_types: &["application/vnd.jupiter.jdx+json"],
        signatures: &[],
        related_formats: &[],
    },
};
