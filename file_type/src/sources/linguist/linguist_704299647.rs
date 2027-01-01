use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_704299647: FileType = FileType {
    file_format: &FileFormat {
        id: 704_299_647,
        source_type: SourceType::Linguist,
        name: "MiniScript",
        extensions: &["ms"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
