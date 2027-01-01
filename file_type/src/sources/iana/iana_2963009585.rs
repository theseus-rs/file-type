use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2963009585: FileType = FileType {
    file_format: &FileFormat {
        id: 2_963_009_585,
        source_type: SourceType::Iana,
        name: "vnd.drawoble.drawing+zip",
        extensions: &[],
        media_types: &["application/vnd.drawoble.drawing+zip"],
        signatures: &[],
        related_formats: &[],
    },
};
