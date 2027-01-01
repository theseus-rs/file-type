use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_968586875: FileType = FileType {
    file_format: &FileFormat {
        id: 968_586_875,
        source_type: SourceType::Linguist,
        name: "DAX",
        extensions: &["dax"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
