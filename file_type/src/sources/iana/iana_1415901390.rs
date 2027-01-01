use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_1415901390: FileType = FileType {
    file_format: &FileFormat {
        id: 1_415_901_390,
        source_type: SourceType::Iana,
        name: "vnd.aep+zip",
        extensions: &[],
        media_types: &["application/vnd.aep+zip"],
        signatures: &[],
        related_formats: &[],
    },
};
