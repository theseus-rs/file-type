use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_3939529571: FileType = FileType {
    file_format: &FileFormat {
        id: 3_939_529_571,
        source_type: SourceType::Iana,
        name: "vnd.pebblestream.psosf+zip",
        extensions: &[],
        media_types: &["application/vnd.pebblestream.psosf+zip"],
        signatures: &[],
        related_formats: &[],
    },
};
