use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_140644225: FileType = FileType {
    file_format: &FileFormat {
        id: 140_644_225,
        source_type: SourceType::Wikidata,
        name: "Canadian Avalanche Association Markup Language file format",
        extensions: &["caaml"],
        media_types: &["application/xml"],
        signatures: &[],
        related_formats: &[],
    },
};
