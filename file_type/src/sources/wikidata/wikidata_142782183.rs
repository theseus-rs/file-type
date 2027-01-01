use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_142782183: FileType = FileType {
    file_format: &FileFormat {
        id: 142_782_183,
        source_type: SourceType::Wikidata,
        name: "Q142782183",
        extensions: &["imzML"],
        media_types: &["text/xml"],
        signatures: &[],
        related_formats: &[],
    },
};
