use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_627066216: FileType = FileType {
    file_format: &FileFormat {
        id: 627_066_216,
        source_type: SourceType::Linguist,
        name: "SysML",
        extensions: &["sysml"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
