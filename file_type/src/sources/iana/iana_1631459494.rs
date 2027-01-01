use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_1631459494: FileType = FileType {
    file_format: &FileFormat {
        id: 1_631_459_494,
        source_type: SourceType::Iana,
        name: "vnd.godot.project.binary",
        extensions: &[],
        media_types: &["application/vnd.godot.project.binary"],
        signatures: &[],
        related_formats: &[],
    },
};
