use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2307787051: FileType = FileType {
    file_format: &FileFormat {
        id: 2_307_787_051,
        source_type: SourceType::Iana,
        name: "vnd.fabylon.book",
        extensions: &[],
        media_types: &["application/vnd.fabylon.book"],
        signatures: &[],
        related_formats: &[],
    },
};
