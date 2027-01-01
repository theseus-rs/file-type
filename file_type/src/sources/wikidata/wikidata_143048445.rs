use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_143048445: FileType = FileType {
    file_format: &FileFormat {
        id: 143_048_445,
        source_type: SourceType::Wikidata,
        name: "Antix Game Player component",
        extensions: &["atx"],
        media_types: &["application/vnd.antix.game-component"],
        signatures: &[],
        related_formats: &[],
    },
};
