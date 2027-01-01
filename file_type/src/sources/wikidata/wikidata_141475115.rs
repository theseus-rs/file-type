use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141475115: FileType = FileType {
    file_format: &FileFormat {
        id: 141_475_115,
        source_type: SourceType::Wikidata,
        name: "Tekla Structures shape file format",
        extensions: &["tsc"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
