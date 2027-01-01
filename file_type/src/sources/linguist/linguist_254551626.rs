use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_254551626: FileType = FileType {
    file_format: &FileFormat {
        id: 254_551_626,
        source_type: SourceType::Linguist,
        name: "Artistic Style Configuration",
        extensions: &[],
        media_types: &["text/x-properties"],
        signatures: &[],
        related_formats: &[],
    },
};
