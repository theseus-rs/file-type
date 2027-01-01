use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_124121082: FileType = FileType {
    file_format: &FileFormat {
        id: 124_121_082,
        source_type: SourceType::Linguist,
        name: "env-spec",
        extensions: &[],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
