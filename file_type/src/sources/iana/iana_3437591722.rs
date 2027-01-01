use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_3437591722: FileType = FileType {
    file_format: &FileFormat {
        id: 3_437_591_722,
        source_type: SourceType::Iana,
        name: "cose-c509-crtemplate+cbor",
        extensions: &[],
        media_types: &["application/cose-c509-crtemplate+cbor"],
        signatures: &[],
        related_formats: &[],
    },
};
