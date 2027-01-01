use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_206921123: FileType = FileType {
    file_format: &FileFormat {
        id: 206_921_123,
        source_type: SourceType::Linguist,
        name: "BBCode",
        extensions: &["bbcode"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
