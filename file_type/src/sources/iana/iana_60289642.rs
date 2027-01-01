use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_60289642: FileType = FileType {
    file_format: &FileFormat {
        id: 60_289_642,
        source_type: SourceType::Iana,
        name: "vnd.geml",
        extensions: &[],
        media_types: &["text/vnd.geml"],
        signatures: &[],
        related_formats: &[],
    },
};
