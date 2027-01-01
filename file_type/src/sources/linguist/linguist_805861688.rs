use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_805861688: FileType = FileType {
    file_format: &FileFormat {
        id: 805_861_688,
        source_type: SourceType::Linguist,
        name: "ImHex Pattern Language",
        extensions: &["hexpat"],
        media_types: &["text/x-csrc"],
        signatures: &[],
        related_formats: &[],
    },
};
