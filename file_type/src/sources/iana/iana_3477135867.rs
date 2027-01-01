use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_3477135867: FileType = FileType {
    file_format: &FileFormat {
        id: 3_477_135_867,
        source_type: SourceType::Iana,
        name: "vnd.jupyter",
        extensions: &[],
        media_types: &["application/vnd.jupyter"],
        signatures: &[],
        related_formats: &[],
    },
};
