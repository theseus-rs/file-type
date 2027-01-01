use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_214100541: FileType = FileType {
    file_format: &FileFormat {
        id: 214_100_541,
        source_type: SourceType::Linguist,
        name: "Lumerical Script",
        extensions: &["lsf"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
