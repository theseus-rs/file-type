use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_735748450: FileType = FileType {
    file_format: &FileFormat {
        id: 735_748_450,
        source_type: SourceType::Linguist,
        name: "Veryl",
        extensions: &["veryl"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
