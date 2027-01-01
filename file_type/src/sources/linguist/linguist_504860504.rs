use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_504860504: FileType = FileType {
    file_format: &FileFormat {
        id: 504_860_504,
        source_type: SourceType::Linguist,
        name: "JASS",
        extensions: &["j"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
