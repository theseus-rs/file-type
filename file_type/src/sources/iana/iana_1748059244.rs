use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_1748059244: FileType = FileType {
    file_format: &FileFormat {
        id: 1_748_059_244,
        source_type: SourceType::Iana,
        name: "vnd.fabrictd.fraw",
        extensions: &[],
        media_types: &["image/vnd.fabrictd.fraw"],
        signatures: &[],
        related_formats: &[],
    },
};
