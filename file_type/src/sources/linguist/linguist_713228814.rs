use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_713228814: FileType = FileType {
    file_format: &FileFormat {
        id: 713_228_814,
        source_type: SourceType::Linguist,
        name: "Rhai",
        extensions: &["rhai"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
