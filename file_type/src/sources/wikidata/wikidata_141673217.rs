use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141673217: FileType = FileType {
    file_format: &FileFormat {
        id: 141_673_217,
        source_type: SourceType::Wikidata,
        name: "SolveSpace file format",
        extensions: &["slvs"],
        media_types: &["text/plain"],
        signatures: &[],
        related_formats: &[],
    },
};
