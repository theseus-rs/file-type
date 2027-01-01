use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2312907462: FileType = FileType {
    file_format: &FileFormat {
        id: 2_312_907_462,
        source_type: SourceType::Iana,
        name: "vnd.c3voc.schedule+json",
        extensions: &[],
        media_types: &["application/vnd.c3voc.schedule+json"],
        signatures: &[],
        related_formats: &[],
    },
};
