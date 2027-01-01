use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2853052171: FileType = FileType {
    file_format: &FileFormat {
        id: 2_853_052_171,
        source_type: SourceType::Iana,
        name: "vnd.tablafocus.notation",
        extensions: &[],
        media_types: &["application/vnd.tablafocus.notation"],
        signatures: &[],
        related_formats: &[],
    },
};
