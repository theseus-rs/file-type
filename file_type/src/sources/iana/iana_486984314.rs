use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_486984314: FileType = FileType {
    file_format: &FileFormat {
        id: 486_984_314,
        source_type: SourceType::Iana,
        name: "vnd.ibus+json",
        extensions: &[],
        media_types: &["application/vnd.ibus+json"],
        signatures: &[],
        related_formats: &[],
    },
};
