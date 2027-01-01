use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_1064163815: FileType = FileType {
    file_format: &FileFormat {
        id: 1_064_163_815,
        source_type: SourceType::Linguist,
        name: "Indent Profile",
        extensions: &[],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
