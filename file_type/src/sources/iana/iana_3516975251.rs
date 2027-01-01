use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_3516975251: FileType = FileType {
    file_format: &FileFormat {
        id: 3_516_975_251,
        source_type: SourceType::Iana,
        name: "dc+sd-jwt",
        extensions: &[],
        media_types: &["application/dc+sd-jwt"],
        signatures: &[],
        related_formats: &[],
    },
};
