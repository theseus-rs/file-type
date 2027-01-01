use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_1058854440: FileType = FileType {
    file_format: &FileFormat {
        id: 1_058_854_440,
        source_type: SourceType::Linguist,
        name: "METAFONT",
        extensions: &["mf"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
