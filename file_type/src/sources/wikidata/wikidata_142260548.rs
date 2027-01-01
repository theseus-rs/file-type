use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_142260548: FileType = FileType {
    file_format: &FileFormat {
        id: 142_260_548,
        source_type: SourceType::Wikidata,
        name: "IBM InfoSphere Blueprint Director Document format",
        extensions: &["bpt"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
