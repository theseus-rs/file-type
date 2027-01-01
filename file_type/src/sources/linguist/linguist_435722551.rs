use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_435722551: FileType = FileType {
    file_format: &FileFormat {
        id: 435_722_551,
        source_type: SourceType::Linguist,
        name: "KerML",
        extensions: &["kerml"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
