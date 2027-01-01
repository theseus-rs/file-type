use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_32760317: FileType = FileType {
    file_format: &FileFormat {
        id: 32_760_317,
        source_type: SourceType::Linguist,
        name: "STEP",
        extensions: &["step", "stp"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
