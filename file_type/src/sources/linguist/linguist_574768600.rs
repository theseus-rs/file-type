use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_574768600: FileType = FileType {
    file_format: &FileFormat {
        id: 574_768_600,
        source_type: SourceType::Linguist,
        name: "Skip",
        extensions: &["sk"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
