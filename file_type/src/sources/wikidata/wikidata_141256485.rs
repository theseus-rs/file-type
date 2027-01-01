use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141256485: FileType = FileType {
    file_format: &FileFormat {
        id: 141_256_485,
        source_type: SourceType::Wikidata,
        name: "Vellum Solids file format",
        extensions: &["vs"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
