use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_516874200: FileType = FileType {
    file_format: &FileFormat {
        id: 516_874_200,
        source_type: SourceType::Linguist,
        name: "Tape",
        extensions: &["tape"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
