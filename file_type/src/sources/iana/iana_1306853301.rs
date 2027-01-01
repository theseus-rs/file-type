use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_1306853301: FileType = FileType {
    file_format: &FileFormat {
        id: 1_306_853_301,
        source_type: SourceType::Iana,
        name: "vnd.krypteon.krpt",
        extensions: &[],
        media_types: &["application/vnd.krypteon.krpt"],
        signatures: &[],
        related_formats: &[],
    },
};
