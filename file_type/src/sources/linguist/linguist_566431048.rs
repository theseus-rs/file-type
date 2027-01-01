use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_566431048: FileType = FileType {
    file_format: &FileFormat {
        id: 566_431_048,
        source_type: SourceType::Linguist,
        name: "Aleo",
        extensions: &["aleo"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
