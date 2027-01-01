use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_423304113: FileType = FileType {
    file_format: &FileFormat {
        id: 423_304_113,
        source_type: SourceType::Linguist,
        name: "IFC",
        extensions: &["ifc"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
