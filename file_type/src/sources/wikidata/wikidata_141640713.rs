use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141640713: FileType = FileType {
    file_format: &FileFormat {
        id: 141_640_713,
        source_type: SourceType::Wikidata,
        name: "INTERLIS Model File, version 2.4",
        extensions: &["ili"],
        media_types: &["text/plain"],
        signatures: &[],
        related_formats: &[],
    },
};
