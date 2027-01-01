use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_678673060: FileType = FileType {
    file_format: &FileFormat {
        id: 678_673_060,
        source_type: SourceType::Linguist,
        name: "Tolk",
        extensions: &["tolk"],
        media_types: &["text/x-styl"],
        signatures: &[],
        related_formats: &[],
    },
};
