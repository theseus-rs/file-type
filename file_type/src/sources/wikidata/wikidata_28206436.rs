use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_28206436: FileType = FileType {
    file_format: &FileFormat {
        id: 28_206_436,
        source_type: SourceType::Wikidata,
        name: "JPS",
        extensions: &["jps"],
        media_types: &["image/jpeg"],
        signatures: &[],
        related_formats: &[],
    },
};
