use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_140720834: FileType = FileType {
    file_format: &FileFormat {
        id: 140_720_834,
        source_type: SourceType::Wikidata,
        name: "Discus Project File 2-3",
        extensions: &["cdl"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
