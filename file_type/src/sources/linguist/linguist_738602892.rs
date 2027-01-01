use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_738602892: FileType = FileType {
    file_format: &FileFormat {
        id: 738_602_892,
        source_type: SourceType::Linguist,
        name: "lsFusion",
        extensions: &["lsf"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
