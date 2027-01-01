use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_52486065: FileType = FileType {
    file_format: &FileFormat {
        id: 52_486_065,
        source_type: SourceType::Linguist,
        name: "Uiua",
        extensions: &["ua"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
