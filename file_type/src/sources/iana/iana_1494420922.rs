use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_1494420922: FileType = FileType {
    file_format: &FileFormat {
        id: 1_494_420_922,
        source_type: SourceType::Iana,
        name: "vnd.godot.scene.binary",
        extensions: &[],
        media_types: &["model/vnd.godot.scene.binary"],
        signatures: &[],
        related_formats: &[],
    },
};
