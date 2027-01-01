use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2504058532: FileType = FileType {
    file_format: &FileFormat {
        id: 2_504_058_532,
        source_type: SourceType::Iana,
        name: "vnd.pygrassreal.py3s",
        extensions: &[],
        media_types: &["model/vnd.pygrassreal.py3s"],
        signatures: &[],
        related_formats: &[],
    },
};
