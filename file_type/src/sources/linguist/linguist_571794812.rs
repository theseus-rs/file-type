use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_571794812: FileType = FileType {
    file_format: &FileFormat {
        id: 571_794_812,
        source_type: SourceType::Linguist,
        name: "Bend",
        extensions: &["bend"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
