use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_658370221: FileType = FileType {
    file_format: &FileFormat {
        id: 658_370_221,
        source_type: SourceType::Linguist,
        name: "Cedar",
        extensions: &["cedar"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
