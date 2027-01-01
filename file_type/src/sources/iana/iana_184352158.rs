use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_184352158: FileType = FileType {
    file_format: &FileFormat {
        id: 184_352_158,
        source_type: SourceType::Iana,
        name: "vnd.fiduswriter+zip",
        extensions: &[],
        media_types: &["application/vnd.fiduswriter+zip"],
        signatures: &[],
        related_formats: &[],
    },
};
