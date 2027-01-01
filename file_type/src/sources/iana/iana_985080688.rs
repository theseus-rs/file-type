use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_985080688: FileType = FileType {
    file_format: &FileFormat {
        id: 985_080_688,
        source_type: SourceType::Iana,
        name: "vnd.emirian.blueprint",
        extensions: &[],
        media_types: &["application/vnd.emirian.blueprint"],
        signatures: &[],
        related_formats: &[],
    },
};
