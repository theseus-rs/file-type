use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141612034: FileType = FileType {
    file_format: &FileFormat {
        id: 141_612_034,
        source_type: SourceType::Wikidata,
        name: "multi-sheet tab-separated values",
        extensions: &["mtsv"],
        media_types: &["text/prs.mtsv"],
        signatures: &[],
        related_formats: &[],
    },
};
