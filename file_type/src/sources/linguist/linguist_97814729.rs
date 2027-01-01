use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_97814729: FileType = FileType {
    file_format: &FileFormat {
        id: 97_814_729,
        source_type: SourceType::Linguist,
        name: "ARM Assembly",
        extensions: &["s"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
