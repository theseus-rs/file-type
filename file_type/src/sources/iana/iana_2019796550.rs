use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2019796550: FileType = FileType {
    file_format: &FileFormat {
        id: 2_019_796_550,
        source_type: SourceType::Iana,
        name: "cose-c509-pem+cbor",
        extensions: &[],
        media_types: &["application/cose-c509-pem+cbor"],
        signatures: &[],
        related_formats: &[],
    },
};
