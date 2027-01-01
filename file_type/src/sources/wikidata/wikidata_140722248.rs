use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_140722248: FileType = FileType {
    file_format: &FileFormat {
        id: 140_722_248,
        source_type: SourceType::Wikidata,
        name: "Discus Project File 4",
        extensions: &["cd4"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
