use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_180832205: FileType = FileType {
    file_format: &FileFormat {
        id: 180_832_205,
        source_type: SourceType::Linguist,
        name: "Verse",
        extensions: &["verse"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
