use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141898239: FileType = FileType {
    file_format: &FileFormat {
        id: 141_898_239,
        source_type: SourceType::Wikidata,
        name: "ABook audiobook file",
        extensions: &["abook"],
        media_types: &["application/vnd.ngdtuanh.abook+zip"],
        signatures: &[],
        related_formats: &[],
    },
};
