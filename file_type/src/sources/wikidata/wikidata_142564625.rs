use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_142564625: FileType = FileType {
    file_format: &FileFormat {
        id: 142_564_625,
        source_type: SourceType::Wikidata,
        name: "Q142564625",
        extensions: &["pmd"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
