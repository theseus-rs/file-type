use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_252360067: FileType = FileType {
    file_format: &FileFormat {
        id: 252_360_067,
        source_type: SourceType::Linguist,
        name: "FPP",
        extensions: &["fpp", "fppi"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
