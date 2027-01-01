use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141612930: FileType = FileType {
    file_format: &FileFormat {
        id: 141_612_930,
        source_type: SourceType::Wikidata,
        name: "Abaqus input file",
        extensions: &["inp"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
