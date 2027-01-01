use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_993355937: FileType = FileType {
    file_format: &FileFormat {
        id: 993_355_937,
        source_type: SourceType::Linguist,
        name: "B (Formal Method)",
        extensions: &["mch"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
