use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_279301301: FileType = FileType {
    file_format: &FileFormat {
        id: 279_301_301,
        source_type: SourceType::Linguist,
        name: "Gno",
        extensions: &["gno"],
        media_types: &["text/x-go"],
        signatures: &[],
        related_formats: &[],
    },
};
