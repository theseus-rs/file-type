use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_897293049: FileType = FileType {
    file_format: &FileFormat {
        id: 897_293_049,
        source_type: SourceType::Linguist,
        name: "Goose",
        extensions: &["goose"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
