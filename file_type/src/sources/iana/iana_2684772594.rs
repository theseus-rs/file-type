use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2684772594: FileType = FileType {
    file_format: &FileFormat {
        id: 2_684_772_594,
        source_type: SourceType::Iana,
        name: "vnd.dai",
        extensions: &[],
        media_types: &["application/vnd.dai"],
        signatures: &[],
        related_formats: &[],
    },
};
