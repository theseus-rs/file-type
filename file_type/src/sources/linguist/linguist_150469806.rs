use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_150469806: FileType = FileType {
    file_format: &FileFormat {
        id: 150_469_806,
        source_type: SourceType::Linguist,
        name: "Compact",
        extensions: &["compact"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
