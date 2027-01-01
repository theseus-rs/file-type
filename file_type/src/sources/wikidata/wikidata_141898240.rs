use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141898240: FileType = FileType {
    file_format: &FileFormat {
        id: 141_898_240,
        source_type: SourceType::Wikidata,
        name: "ABook project file",
        extensions: &["abookproj"],
        media_types: &["application/vnd.ngdtuanh.abookproj+zip"],
        signatures: &[],
        related_formats: &[],
    },
};
