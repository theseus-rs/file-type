use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_4190532861: FileType = FileType {
    file_format: &FileFormat {
        id: 4_190_532_861,
        source_type: SourceType::Iana,
        name: "vnd.ngdtuanh.abook+zip",
        extensions: &[],
        media_types: &["application/vnd.ngdtuanh.abook+zip"],
        signatures: &[],
        related_formats: &[],
    },
};
