use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_561538170: FileType = FileType {
    file_format: &FileFormat {
        id: 561_538_170,
        source_type: SourceType::Iana,
        name: "vnd.godot.gdshader",
        extensions: &[],
        media_types: &["text/vnd.godot.gdshader"],
        signatures: &[],
        related_formats: &[],
    },
};
