use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_372: FileType = FileType {
    file_format: &FileFormat {
        id: 372,
        source_type: SourceType::Linguist,
        name: "Text",
        extensions: &["fr", "nb", "ncl", "no", "txt"],
        media_types: &["text/plain"],
        signatures: &[],
        related_formats: &[],
    },
};
