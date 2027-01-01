use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_128466777: FileType = FileType {
    file_format: &FileFormat {
        id: 128_466_777,
        source_type: SourceType::Linguist,
        name: "CLLE",
        extensions: &["clle", "clp"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
