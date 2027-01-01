use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_980104359: FileType = FileType {
    file_format: &FileFormat {
        id: 980_104_359,
        source_type: SourceType::Linguist,
        name: "BBC BASIC",
        extensions: &["bas"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
