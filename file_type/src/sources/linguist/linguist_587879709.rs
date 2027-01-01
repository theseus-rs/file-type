use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_587879709: FileType = FileType {
    file_format: &FileFormat {
        id: 587_879_709,
        source_type: SourceType::Linguist,
        name: "Vespa Schema Definition",
        extensions: &["sd"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
