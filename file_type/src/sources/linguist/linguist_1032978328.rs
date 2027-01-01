use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_1032978328: FileType = FileType {
    file_format: &FileFormat {
        id: 1_032_978_328,
        source_type: SourceType::Linguist,
        name: "EasyCrypt",
        extensions: &["ec"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
