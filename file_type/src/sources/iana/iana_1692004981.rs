use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_1692004981: FileType = FileType {
    file_format: &FileFormat {
        id: 1_692_004_981,
        source_type: SourceType::Iana,
        name: "vnd.godot.resource.binary",
        extensions: &[],
        media_types: &["application/vnd.godot.resource.binary"],
        signatures: &[],
        related_formats: &[],
    },
};
