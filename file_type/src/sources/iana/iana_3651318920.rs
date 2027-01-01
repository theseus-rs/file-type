use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_3651318920: FileType = FileType {
    file_format: &FileFormat {
        id: 3_651_318_920,
        source_type: SourceType::Iana,
        name: "cose-c509-pkcs10+cbor",
        extensions: &[],
        media_types: &["application/cose-c509-pkcs10+cbor"],
        signatures: &[],
        related_formats: &[],
    },
};
