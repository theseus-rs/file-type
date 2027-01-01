use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_332108002: FileType = FileType {
    file_format: &FileFormat {
        id: 332_108_002,
        source_type: SourceType::Linguist,
        name: "Silverstripe Templates",
        extensions: &["ss"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
