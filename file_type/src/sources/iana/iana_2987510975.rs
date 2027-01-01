use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2987510975: FileType = FileType {
    file_format: &FileFormat {
        id: 2_987_510_975,
        source_type: SourceType::Iana,
        name: "qml",
        extensions: &[],
        media_types: &["text/qml"],
        signatures: &[],
        related_formats: &[],
    },
};
