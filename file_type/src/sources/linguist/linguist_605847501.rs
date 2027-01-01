use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_605847501: FileType = FileType {
    file_format: &FileFormat {
        id: 605_847_501,
        source_type: SourceType::Linguist,
        name: "Maple",
        extensions: &["maple", "mpl"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
