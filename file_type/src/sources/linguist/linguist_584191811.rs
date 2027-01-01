use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_584191811: FileType = FileType {
    file_format: &FileFormat {
        id: 584_191_811,
        source_type: SourceType::Linguist,
        name: "BIRD2",
        extensions: &[],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
