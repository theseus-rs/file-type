use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_3351574392: FileType = FileType {
    file_format: &FileFormat {
        id: 3_351_574_392,
        source_type: SourceType::Iana,
        name: "vnd.pygrassreal.py4s",
        extensions: &[],
        media_types: &["model/vnd.pygrassreal.py4s"],
        signatures: &[],
        related_formats: &[],
    },
};
