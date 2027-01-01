use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_790066842: FileType = FileType {
    file_format: &FileFormat {
        id: 790_066_842,
        source_type: SourceType::Linguist,
        name: "Lobster",
        extensions: &["lobster"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
