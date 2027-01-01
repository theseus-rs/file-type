use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_266785623: FileType = FileType {
    file_format: &FileFormat {
        id: 266_785_623,
        source_type: SourceType::Linguist,
        name: "HLASM",
        extensions: &["asm"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
