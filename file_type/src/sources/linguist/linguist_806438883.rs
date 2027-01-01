use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_806438883: FileType = FileType {
    file_format: &FileFormat {
        id: 806_438_883,
        source_type: SourceType::Linguist,
        name: "Device Modeling Language",
        extensions: &["dml"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
