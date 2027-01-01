use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_754733364: FileType = FileType {
    file_format: &FileFormat {
        id: 754_733_364,
        source_type: SourceType::Linguist,
        name: "Skript",
        extensions: &["sk"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
