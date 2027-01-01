use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2488840532: FileType = FileType {
    file_format: &FileFormat {
        id: 2_488_840_532,
        source_type: SourceType::Iana,
        name: "cose-c509-cert+cbor",
        extensions: &[],
        media_types: &["application/cose-c509-cert+cbor"],
        signatures: &[],
        related_formats: &[],
    },
};
