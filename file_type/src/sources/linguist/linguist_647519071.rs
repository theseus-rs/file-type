use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_647519071: FileType = FileType {
    file_format: &FileFormat {
        id: 647_519_071,
        source_type: SourceType::Linguist,
        name: "TSRX",
        extensions: &["tsrx"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
