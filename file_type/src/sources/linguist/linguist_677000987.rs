use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_677000987: FileType = FileType {
    file_format: &FileFormat {
        id: 677_000_987,
        source_type: SourceType::Linguist,
        name: "DataFlex",
        extensions: &["pkg"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
