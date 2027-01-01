use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2957069593: FileType = FileType {
    file_format: &FileFormat {
        id: 2_957_069_593,
        source_type: SourceType::Iana,
        name: "vnd.aethel.package",
        extensions: &[],
        media_types: &["application/vnd.aethel.package"],
        signatures: &[],
        related_formats: &[],
    },
};
