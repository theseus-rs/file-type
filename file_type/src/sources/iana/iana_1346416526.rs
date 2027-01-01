use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_1346416526: FileType = FileType {
    file_format: &FileFormat {
        id: 1_346_416_526,
        source_type: SourceType::Iana,
        name: "vnd.godot.project.text",
        extensions: &[],
        media_types: &["application/vnd.godot.project.text"],
        signatures: &[],
        related_formats: &[],
    },
};
