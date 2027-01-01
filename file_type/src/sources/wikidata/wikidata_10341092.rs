use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_10341092: FileType = FileType {
    file_format: &FileFormat {
        id: 10_341_092,
        source_type: SourceType::Wikidata,
        name: "OpenFlight",
        extensions: &[],
        media_types: &["model/flt"],
        signatures: &[],
        related_formats: &[],
    },
};
