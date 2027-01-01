use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2305916962: FileType = FileType {
    file_format: &FileFormat {
        id: 2_305_916_962,
        source_type: SourceType::Iana,
        name: "cose-c509+cbor",
        extensions: &[],
        media_types: &["application/cose-c509+cbor"],
        signatures: &[],
        related_formats: &[],
    },
};
