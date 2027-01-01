use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_105857640: FileType = FileType {
    file_format: &FileFormat {
        id: 105_857_640,
        source_type: SourceType::Wikidata,
        name: "GNU Info document",
        extensions: &["info"],
        media_types: &["application/x-info"],
        signatures: &[],
        related_formats: &[],
    },
};
