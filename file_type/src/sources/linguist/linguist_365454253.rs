use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_365454253: FileType = FileType {
    file_format: &FileFormat {
        id: 365_454_253,
        source_type: SourceType::Linguist,
        name: "ucode",
        extensions: &["uc"],
        media_types: &["text/javascript"],
        signatures: &[],
        related_formats: &[],
    },
};
