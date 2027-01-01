use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_56612789: FileType = FileType {
    file_format: &FileFormat {
        id: 56_612_789,
        source_type: SourceType::Iana,
        name: "vnd.ootmm.patch+zip",
        extensions: &[],
        media_types: &["application/vnd.ootmm.patch+zip"],
        signatures: &[],
        related_formats: &[],
    },
};
