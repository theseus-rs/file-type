use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2593186532: FileType = FileType {
    file_format: &FileFormat {
        id: 2_593_186_532,
        source_type: SourceType::Iana,
        name: "vnd.prismatic",
        extensions: &[],
        media_types: &["application/vnd.prismatic"],
        signatures: &[],
        related_formats: &[],
    },
};
