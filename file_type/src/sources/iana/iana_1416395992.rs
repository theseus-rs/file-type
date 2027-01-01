use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_1416395992: FileType = FileType {
    file_format: &FileFormat {
        id: 1_416_395_992,
        source_type: SourceType::Iana,
        name: "cose-certhash+cbor",
        extensions: &[],
        media_types: &["application/cose-certhash+cbor"],
        signatures: &[],
        related_formats: &[],
    },
};
