use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_1141873070: FileType = FileType {
    file_format: &FileFormat {
        id: 1_141_873_070,
        source_type: SourceType::Iana,
        name: "vnd.sdf3d.s3d",
        extensions: &[],
        media_types: &["model/vnd.sdf3d.s3d"],
        signatures: &[],
        related_formats: &[],
    },
};
