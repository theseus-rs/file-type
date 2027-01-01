use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2261303623: FileType = FileType {
    file_format: &FileFormat {
        id: 2_261_303_623,
        source_type: SourceType::Iana,
        name: "vnd.salvanote.sal",
        extensions: &[],
        media_types: &["application/vnd.salvanote.sal"],
        signatures: &[],
        related_formats: &[],
    },
};
