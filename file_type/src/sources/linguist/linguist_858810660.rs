use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_858810660: FileType = FileType {
    file_format: &FileFormat {
        id: 858_810_660,
        source_type: SourceType::Linguist,
        name: "WESL",
        extensions: &["wesl"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
