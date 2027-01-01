use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2656642273: FileType = FileType {
    file_format: &FileFormat {
        id: 2_656_642_273,
        source_type: SourceType::Iana,
        name: "vnd.ngdtuanh.abookproj+zip",
        extensions: &[],
        media_types: &["application/vnd.ngdtuanh.abookproj+zip"],
        signatures: &[],
        related_formats: &[],
    },
};
