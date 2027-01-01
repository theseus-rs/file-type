use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_1075237882: FileType = FileType {
    file_format: &FileFormat {
        id: 1_075_237_882,
        source_type: SourceType::Iana,
        name: "cose-c509-privkey+cbor",
        extensions: &[],
        media_types: &["application/cose-c509-privkey+cbor"],
        signatures: &[],
        related_formats: &[],
    },
};
