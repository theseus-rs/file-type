use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_1888942281: FileType = FileType {
    file_format: &FileFormat {
        id: 1_888_942_281,
        source_type: SourceType::Iana,
        name: "vnd.nnu.profile+json",
        extensions: &[],
        media_types: &["application/vnd.nnu.profile+json"],
        signatures: &[],
        related_formats: &[],
    },
};
