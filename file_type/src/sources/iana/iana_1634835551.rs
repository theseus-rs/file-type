use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_1634835551: FileType = FileType {
    file_format: &FileFormat {
        id: 1_634_835_551,
        source_type: SourceType::Iana,
        name: "vnd.godot.resource.text",
        extensions: &[],
        media_types: &["application/vnd.godot.resource.text"],
        signatures: &[],
        related_formats: &[],
    },
};
