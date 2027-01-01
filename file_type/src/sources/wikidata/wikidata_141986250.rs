use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141986250: FileType = FileType {
    file_format: &FileFormat {
        id: 141_986_250,
        source_type: SourceType::Wikidata,
        name: "Substance 3D asset file",
        extensions: &["sbsar"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
