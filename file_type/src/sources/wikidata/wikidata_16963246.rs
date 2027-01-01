use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_16963246: FileType = FileType {
    file_format: &FileFormat {
        id: 16_963_246,
        source_type: SourceType::Wikidata,
        name: "Inside Outside Beginning",
        extensions: &["txt"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
