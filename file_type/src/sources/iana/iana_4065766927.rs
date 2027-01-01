use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_4065766927: FileType = FileType {
    file_format: &FileFormat {
        id: 4_065_766_927,
        source_type: SourceType::Iana,
        name: "vnd.godot.gdscript",
        extensions: &[],
        media_types: &["text/vnd.godot.gdscript"],
        signatures: &[],
        related_formats: &[],
    },
};
