use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_78087571: FileType = FileType {
    file_format: &FileFormat {
        id: 78_087_571,
        source_type: SourceType::Linguist,
        name: "PL/I",
        extensions: &["pl1", "pli"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
