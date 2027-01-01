use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_657689393: FileType = FileType {
    file_format: &FileFormat {
        id: 657_689_393,
        source_type: SourceType::Iana,
        name: "vnd.godot.scene.text",
        extensions: &[],
        media_types: &["model/vnd.godot.scene.text"],
        signatures: &[],
        related_formats: &[],
    },
};
