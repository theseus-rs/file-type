use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141613216: FileType = FileType {
    file_format: &FileFormat {
        id: 141_613_216,
        source_type: SourceType::Wikidata,
        name: "Nastran geometry file",
        extensions: &["bdf"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
