use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141474996: FileType = FileType {
    file_format: &FileFormat {
        id: 141_474_996,
        source_type: SourceType::Wikidata,
        name: "Tekla Structural Designer neutral file format",
        extensions: &["cxl"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
