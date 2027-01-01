use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_534204182: FileType = FileType {
    file_format: &FileFormat {
        id: 534_204_182,
        source_type: SourceType::Linguist,
        name: "Vim9 Script",
        extensions: &["vim", "vim9"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
